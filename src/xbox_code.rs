//! Xbox sign-in with a code, without the Xbox app (the only way on Linux, the riskier choice on Windows).
//!
//! Microsoft gives a short code; the person types it at microsoft.com/link and signs in there. No password
//! reaches this program, and the tokens stay in memory: nothing is kept, so every run needs a new code.
//! It uses the sign-in of Minecraft for Android (the method of ardax12/xbox-cloud-save-downloader, MIT),
//! because Xbox Live only opens its cloud saves to apps it knows. Microsoft doesn't support this.
//!
//! `CodeSignIn` only talks to GTA VI's cloud saves of that account, with the same few requests the Xbox app's
//! helper allows (see `allowed`): reads, the cloud's lock, new save files, and a slot's update.

use crate::xbox::{b64, blob_url_ok, new_uuid, Req, Resp, Transport, SCID, STORAGE};
use crate::{Error, Log, Result};
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CLIENT: &str = "0000000048183522";
const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
pub const LINK: &str = "https://www.microsoft.com/link";
const AUTH: &str = "http://auth.xboxlive.com";
const XBOX: &str = "http://xboxlive.com";
const MAX_REPLY: u64 = 64 * 1024 * 1024;
/// What the person reads before they get a code.
pub const WARNING: &str = "Microsoft will show \"Minecraft for Android\". This isn't official and your account could be at risk, but we found no reports of anyone getting banned for it so far.";
pub const STOPPED: &str = "Stopped: the sign-in was cancelled. Nothing was downloaded or sent.";

/// The code on screen while the person signs in.
#[derive(Clone)]
pub struct Waiting {
    pub code: String,
    pub until: Instant,
}

static WAITING: Mutex<Option<Waiting>> = Mutex::new(None);
static CANCEL: AtomicBool = AtomicBool::new(false);

/// The code to show right now, if a sign-in is waiting for the person.
pub fn waiting() -> Option<Waiting> {
    WAITING.lock().map(|w| w.clone()).unwrap_or(None)
}

/// Stops the sign-in that is waiting.
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// Shows the code for as long as it lives.
struct Shown;

impl Shown {
    fn new(code: &str, valid: Duration) -> Shown {
        CANCEL.store(false, Ordering::SeqCst);
        if let Ok(mut w) = WAITING.lock() {
            *w = Some(Waiting { code: code.to_string(), until: Instant::now() + valid });
        }
        Shown
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        if let Ok(mut w) = WAITING.lock() {
            *w = None;
        }
    }
}

/// Waits, in short steps so Cancel works at once.
fn wait(d: Duration) -> Result<()> {
    let end = Instant::now() + d;
    while Instant::now() < end {
        if CANCEL.load(Ordering::SeqCst) {
            return Err(Error::user(STOPPED));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Tests: shows a made-up code for GTA6SAVE_FAKE_CODE_SECONDS seconds (default 0).
pub fn fake_wait(log: Log) -> Result<()> {
    let s = std::env::var("GTA6SAVE_FAKE_CODE_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(0u64);
    log(&say_code("ABCD1234"));
    let _shown = Shown::new("ABCD1234", Duration::from_secs(900));
    wait(Duration::from_secs(s))
}

fn say_code(code: &str) -> String {
    format!("\nOpen {} on any device and type this code:  {}\nSign in there with the account you play GTA VI on. Microsoft will show \"Minecraft for Android\".\nWaiting for you...\n", LINK, code)
}

fn url_b64(d: &[u8]) -> String {
    b64(d).trim_end_matches('=').replace('+', "-").replace('/', "_")
}

/// The path and query of an https address.
fn path_of(url: &str) -> &str {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    rest.find('/').map(|i| &rest[i..]).unwrap_or("/")
}

/// The proof key of this run, which signs every request to Xbox Live.
struct Key {
    pair: EcdsaKeyPair,
    rng: SystemRandom,
}

impl Key {
    fn new() -> Result<Key> {
        let rng = SystemRandom::new();
        let bad = |_| Error::other("couldn't make a key for the Xbox sign-in");
        let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).map_err(bad)?;
        let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, doc.as_ref(), &rng).map_err(|_| Error::other("couldn't make a key for the Xbox sign-in"))?;
        Ok(Key { pair, rng })
    }
    fn proof(&self) -> Value {
        let p = self.pair.public_key().as_ref(); // 04, x, y
        json!({"crv": "P-256", "alg": "ES256", "use": "sig", "kty": "EC", "x": url_b64(&p[1..33]), "y": url_b64(&p[33..65])})
    }
    /// The bytes signed for a request (signing policy 1), and the header's start (version, time).
    fn message(time: u64, method: &str, url: &str, auth: &str, body: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let mut head = 1u32.to_be_bytes().to_vec();
        head.extend_from_slice(&time.to_be_bytes());
        let mut m = Vec::new();
        for part in [&head[..4], &head[4..], method.as_bytes(), path_of(url).as_bytes(), auth.as_bytes(), body] {
            m.extend_from_slice(part);
            m.push(0);
        }
        (m, head)
    }
    fn signature(&self, method: &str, url: &str, auth: &str, body: &[u8]) -> std::result::Result<String, String> {
        // a Windows file time: 100 ns steps since 1601
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let (m, mut head) = Self::message((secs + 11_644_473_600) * 10_000_000, method, url, auth, body);
        let s = self.pair.sign(&self.rng, &m).map_err(|_| "couldn't sign the request".to_string())?;
        head.extend_from_slice(s.as_ref());
        Ok(b64(&head))
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into()
}

fn http(a: &ureq::Agent, method: &str, url: &str, headers: &[(String, String)], body: &[u8]) -> std::result::Result<Resp, String> {
    let mut b = ureq::http::Request::builder().method(method).uri(url);
    for (k, v) in headers {
        b = b.header(k.as_str(), v.as_str());
    }
    // an error's text can name the address: only say what went wrong
    let short = |e: ureq::Error| match e {
        ureq::Error::Timeout(_) => "it took too long".to_string(),
        ureq::Error::HostNotFound => "no internet connection".to_string(),
        ureq::Error::Io(e) => e.to_string(),
        _ => "the connection failed".to_string(),
    };
    // a PUT or POST without content still says so (Content-Length: 0)
    let sent = if body.is_empty() && !matches!(method, "PUT" | "POST") {
        a.run(b.body(()).map_err(|_| "a bad request")?)
    } else {
        a.run(b.body(body).map_err(|_| "a bad request")?)
    };
    let mut r = sent.map_err(short)?;
    let mut hs = BTreeMap::new();
    for (k, v) in r.headers() {
        hs.insert(k.as_str().to_ascii_lowercase(), v.to_str().unwrap_or("").to_string());
    }
    let status = r.status().as_u16();
    let body = r.body_mut().with_config().limit(MAX_REPLY).read_to_vec().map_err(short)?;
    Ok(Resp { status, headers: hs, body })
}

/// Sign-in requests can be asked again safely, so a network hiccup doesn't waste the person's code.
fn http_again(a: &ureq::Agent, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<Resp> {
    let mut last = String::new();
    for i in 1..=5u64 {
        match http(a, "POST", url, headers, body) {
            Ok(r) if r.status < 500 && r.status != 429 => return Ok(r),
            Ok(r) => last = format!("HTTP {}", r.status),
            Err(e) => last = e,
        }
        if i < 5 {
            wait(Duration::from_secs(2 * i))?;
        }
    }
    Err(Error::user(format!("No answer from Microsoft's sign-in ({}).\nCheck your internet connection and try again.", last)))
}

fn form(a: &ureq::Agent, url: &str, fields: &[(&str, &str)]) -> Result<(u16, Value)> {
    let body: Vec<String> = fields.iter().map(|(k, v)| format!("{}={}", k, crate::xbox::quote(v, ""))).collect();
    let h = [("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()), ("Accept".to_string(), "application/json".to_string())];
    let r = http_again(a, url, &h, body.join("&").as_bytes())?;
    Ok((r.status, serde_json::from_slice(&r.body).unwrap_or(Value::Null)))
}

/// Why Xbox Live said no, in plain words.
fn refusal(step: &str, status: u16, xerr: u64) -> String {
    match xerr {
        2148916233 => "This Microsoft account has no Xbox profile.\nSign in with the account you play GTA VI on.".into(),
        2148916235 => "Xbox Live isn't available in this account's country.".into(),
        2148916236 | 2148916237 => "Xbox Live wants this account to prove its age first. Do that on xbox.com, then try again.".into(),
        2148916238 => "This is a child account: an adult has to add it to a Microsoft family first.".into(),
        _ => format!("Xbox Live didn't accept the sign-in ({}, HTTP {}, Xbox error {}).\nMicrosoft may have closed this way in. On Windows, use the Xbox app's sign-in instead.", step, status, xerr),
    }
}

pub struct CodeSignIn {
    agent: ureq::Agent,
    key: Key,
    device: String,
    user: String,
    auth: String,
    xuid: String,
    gamertag: String,
}

impl CodeSignIn {
    fn token(a: &ureq::Agent, key: &Key, step: &str, url: &str, party: &str, props: Value) -> Result<Value> {
        let body = json!({"RelyingParty": party, "TokenType": "JWT", "Properties": props}).to_string().into_bytes();
        let sig = key.signature("POST", url, "", &body).map_err(Error::other)?;
        let h: Vec<(String, String)> = [("Content-Type", "application/json"), ("Accept", "application/json"), ("x-xbl-contract-version", "1"), ("Signature", &sig)]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let r = http_again(a, url, &h, &body)?;
        let v: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
        if r.status != 200 || v.get("Token").and_then(|t| t.as_str()).is_none() {
            let from_header = r.headers.get("x-err").and_then(|x| x.trim().parse().ok());
            let xerr = v.get("XErr").and_then(|x| x.as_u64()).or(from_header).unwrap_or(0);
            return Err(Error::user(refusal(step, r.status, xerr)));
        }
        Ok(v)
    }

    /// The last step: a token for Xbox Live's services (asked again after a 401).
    fn authorize(&mut self) -> Result<()> {
        let props = json!({"SandboxId": "RETAIL", "UserTokens": [self.user], "DeviceToken": self.device});
        let v = Self::token(&self.agent, &self.key, "services", "https://xsts.auth.xboxlive.com/xsts/authorize", XBOX, props)?;
        let me = v.pointer("/DisplayClaims/xui/0").cloned().unwrap_or(Value::Null);
        let s = |k: &str| me.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let (hash, xuid) = (s("uhs"), s("xid"));
        if hash.is_empty() || xuid.is_empty() || !xuid.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Error::other("The Xbox sign-in gave no account."));
        }
        self.auth = format!("XBL3.0 x={};{}", hash, v["Token"].as_str().unwrap_or(""));
        self.xuid = xuid;
        self.gamertag = Some(s("gtg")).filter(|g| !g.is_empty()).unwrap_or_else(|| "your account".into());
        Ok(())
    }

    /// Signs in: shows a code and waits until the person has used it.
    pub fn start(log: Log) -> Result<CodeSignIn> {
        CANCEL.store(false, Ordering::SeqCst);
        let (a, key) = (agent(), Key::new()?);
        log("Asking Microsoft for a sign-in code...");
        // the device first: if Xbox Live refuses it, the person doesn't have to sign in for nothing
        let id = || format!("{{{}}}", new_uuid().to_ascii_lowercase());
        let props = json!({"AuthMethod": "ProofOfPossession", "Id": id(), "DeviceType": "Win32", "SerialNumber": id(), "Version": "0.0.0", "ProofKey": key.proof()});
        let device = Self::token(&a, &key, "device", "https://device.auth.xboxlive.com/device/authenticate", AUTH, props)?;
        let (st, c) = form(&a, "https://login.live.com/oauth20_connect.srf", &[("client_id", CLIENT), ("scope", SCOPE), ("response_type", "device_code")])?;
        let get = |k: &str| c.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let (code, ticket) = (get("user_code").to_string(), get("device_code").to_string());
        let sane = (4..=16).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if st != 200 || ticket.is_empty() || !sane {
            return Err(Error::user(format!("Microsoft gave no sign-in code (HTTP {}).\nTry again later. On Windows, use the Xbox app's sign-in instead.", st)));
        }
        let valid = Duration::from_secs(c.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(900).clamp(60, 1800));
        let mut every = c.get("interval").and_then(|v| v.as_u64()).unwrap_or(5).clamp(1, 30);
        log(&say_code(&code));
        let ms = {
            let _shown = Shown::new(&code, valid);
            let end = Instant::now() + valid;
            loop {
                if Instant::now() >= end {
                    return Err(Error::user("The code ran out before anyone signed in. Try again for a new one."));
                }
                wait(Duration::from_secs(every))?;
                let fields = [("client_id", CLIENT), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"), ("device_code", ticket.as_str())];
                let (st, j) = form(&a, "https://login.live.com/oauth20_token.srf", &fields)?;
                if let Some(t) = j.get("access_token").and_then(|t| t.as_str()).filter(|_| st == 200) {
                    break t.to_string();
                }
                match j.get("error").and_then(|e| e.as_str()).unwrap_or("") {
                    "authorization_pending" => {}
                    "slow_down" => every += 5,
                    "authorization_declined" | "access_denied" => return Err(Error::user("The sign-in was refused on Microsoft's page. Nothing was downloaded or sent.")),
                    "expired_token" | "code_expired" => return Err(Error::user("The code ran out before anyone signed in. Try again for a new one.")),
                    e => {
                        let e: String = e.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(40).collect();
                        return Err(Error::user(format!("Microsoft stopped the sign-in (HTTP {} {}). Try again.", st, e)));
                    }
                }
            }
        };
        let props = json!({"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("t={}", ms)});
        let user = Self::token(&a, &key, "account", "https://user.auth.xboxlive.com/user/authenticate", AUTH, props)?;
        let t = |v: &Value| v["Token"].as_str().unwrap_or("").to_string();
        let mut me = CodeSignIn { agent: a, key, device: t(&device), user: t(&user), auth: String::new(), xuid: String::new(), gamertag: String::new() };
        me.authorize()?;
        Ok(me)
    }
}

/// True for the requests this sign-in may send: reads and writes of GTA VI's cloud saves of this account
/// (signed), and the upload of a new save file to the address the service gave (not signed).
fn allowed(sign: bool, method: &str, url: &str, xuid: &str) -> bool {
    if !sign {
        return method == "PUT" && blob_url_ok(url);
    }
    let root = format!("{}/users/xuid({})/scids/{}", STORAGE, xuid, SCID);
    let Some(rest) = url.strip_prefix(&root) else { return false };
    let path = rest.split('?').next().unwrap_or("").to_ascii_lowercase();
    let kind = match method {
        "GET" => rest.is_empty() || rest.starts_with(['/', '?']),
        "PUT" => rest.starts_with("/lock?") || rest.starts_with("/savedgames/"),
        "POST" => rest.starts_with("/atoms/"),
        "DELETE" => rest.starts_with("/lock?"),
        _ => false,
    };
    kind
        && !["..", "//", "\\", "%2e", "%2f", "%5c", "%00"].iter().any(|x| path.contains(x))
        && !url.contains(['#', ' ', '\r', '\n', '\t'])
}

impl Transport for CodeSignIn {
    fn send(&mut self, r: &Req) -> std::result::Result<Resp, String> {
        if !allowed(r.sign, &r.method, &r.url, &self.xuid) {
            return Err("refused address".into());
        }
        if r.refresh {
            let before = self.xuid.clone();
            self.authorize().map_err(|e| e.to_string())?;
            if self.xuid != before {
                return Err("Xbox Live named another account".into());
            }
        }
        if r.fresh {
            self.agent = agent();
        }
        let mut h = r.headers.clone();
        if r.sign {
            h.push(("Authorization".into(), self.auth.clone()));
            h.push(("Signature".into(), self.key.signature(&r.method, &r.url, &self.auth, &r.body)?));
        }
        #[cfg(test)]
        let url = &tests::local(&r.url);
        #[cfg(not(test))]
        let url = &r.url;
        http(&self.agent, &r.method, url, &h, &r.body)
    }
    fn xuid(&self) -> &str {
        &self.xuid
    }
    fn gamertag(&self) -> &str {
        &self.gamertag
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::xbox_fake::{FakeCloud, BLOB_BASE};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicU16;

    static PORT: AtomicU16 = AtomicU16::new(0);
    const AUTH_HEADER: &str = "XBL3.0 x=1;test";

    /// Tests: the same address on this computer's test server.
    pub fn local(url: &str) -> String {
        format!("http://127.0.0.1:{}/{}", PORT.load(Ordering::SeqCst), url.strip_prefix("https://").unwrap())
    }

    /// A signed-in `CodeSignIn` whose requests really go over HTTP, to a server in front of the fake cloud. The
    /// server checks each signature (and that the upload address never gets the sign-in).
    pub fn signed_in(dir: &std::path::Path) -> CodeSignIn {
        let mut cloud = FakeCloud::open(dir).unwrap();
        let key = Key::new().unwrap();
        let public = key.pair.public_key().as_ref().to_vec();
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        PORT.store(l.local_addr().unwrap().port(), Ordering::SeqCst);
        let me = CodeSignIn {
            agent: ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).build().into(),
            key,
            device: String::new(),
            user: String::new(),
            auth: AUTH_HEADER.into(),
            xuid: cloud.xuid().to_string(),
            gamertag: cloud.gamertag().to_string(),
        };
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                let mut first = line.split(' ');
                let (method, url) = (first.next().unwrap().to_string(), format!("https://{}", &first.next().unwrap()[1..]));
                let mut headers = Vec::new();
                loop {
                    let mut h = String::new();
                    r.read_line(&mut h).unwrap();
                    let Some((k, v)) = h.trim_end().split_once(": ") else { break };
                    headers.push((k.to_string(), v.to_string()));
                }
                let get = |n: &str| headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|h| h.1.clone());
                let len = get("content-length").and_then(|l| l.parse().ok());
                assert!(len.is_some() || !matches!(method.as_str(), "PUT" | "POST"), "{method} without a length");
                let mut body = vec![0; len.unwrap_or(0)];
                r.read_exact(&mut body).unwrap();
                let sign = !url.starts_with(BLOB_BASE);
                assert_eq!(get("authorization").is_some(), sign);
                assert_eq!(get("signature").is_some(), sign);
                if let Some(sig) = get("signature") {
                    let raw = crate::xbox::unb64(&sig).unwrap();
                    let (m, _) = Key::message(u64::from_be_bytes(raw[4..12].try_into().unwrap()), &method, &url, AUTH_HEADER, &body);
                    let pk = ring::signature::UnparsedPublicKey::new(&ring::signature::ECDSA_P256_SHA256_FIXED, &public);
                    pk.verify(&m, &raw[12..]).expect("a wrong signature");
                }
                let a = cloud.send(&Req { method, url, headers, body, sign, refresh: false, fresh: false }).unwrap();
                write!(s, "HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n", a.status, a.body.len()).unwrap();
                for (k, v) in &a.headers {
                    write!(s, "{}: {}\r\n", k, v).unwrap();
                }
                s.write_all(b"\r\n").unwrap();
                s.write_all(&a.body).unwrap();
            }
        });
        me
    }

    #[test]
    fn only_gta6_saves_are_touched() {
        let root = format!("{}/users/xuid(123)/scids/{}", STORAGE, SCID);
        let ok = |m: &str, path: &str| allowed(true, m, &format!("{root}{path}"), "123");
        assert!(ok("GET", "?maxItems=100") && ok("GET", "/SARC0000,savedgame"));
        assert!(ok("PUT", "/lock?x=1") && ok("DELETE", "/lock?x=1"));
        assert!(ok("POST", "/atoms/A?commit=true") && ok("PUT", "/savedgames/SARC0000?x=1"));
        assert!(!ok("DELETE", "/savedgames/SARC0000?x=1") && !ok("DELETE", "/SARC0000,savedgame"));
        assert!(!ok("PUT", "/SARC0000,savedgame") && !ok("POST", "/lock?x=1") && !ok("PATCH", ""));
        assert!(!ok("GET", "x") && !ok("GET", "/../other") && !ok("PUT", "/savedgames/%2e%2e"));
        assert!(!allowed(true, "GET", &format!("{root}?maxItems=100"), "124"));
        assert!(!allowed(true, "GET", "https://example.com/", "123"));
        // the upload address: without the sign-in, and only there
        let blob = "https://store1.blob.core.windows.net/up/A?sig=x";
        assert!(allowed(false, "PUT", blob, "123") && !allowed(false, "GET", blob, "123") && !allowed(true, "PUT", blob, "123"));
        assert!(!allowed(false, "PUT", "https://example.com/up", "123"));
    }

    #[test]
    fn a_signature_checks_out() {
        let k = Key::new().unwrap();
        let url = "https://titlestorage.xboxlive.com/a/b?c=d";
        let raw = crate::xbox::unb64(&k.signature("GET", url, "token", b"body").unwrap()).unwrap();
        assert_eq!(raw.len(), 4 + 8 + 64);
        let time = u64::from_be_bytes(raw[4..12].try_into().unwrap());
        let (m, head) = Key::message(time, "GET", url, "token", b"body");
        assert_eq!(&raw[..12], &head[..]);
        assert!(m.windows(9).any(|w| w == b"/a/b?c=d\0"));
        let pk = ring::signature::UnparsedPublicKey::new(&ring::signature::ECDSA_P256_SHA256_FIXED, k.pair.public_key().as_ref());
        pk.verify(&m, &raw[12..]).unwrap();
    }
}
