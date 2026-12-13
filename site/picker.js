// The route picker on the home page: the steps for every From / To choice. Nothing is sent anywhere.
(() => {
  const EMU = {
    victory: ["Victory", "zip"], mandy: ["Mandy (Leonida launcher)", "zip"], vodka: ["VODKA"], larpcity: ["LarpCity"], minixs: ["MiniXS"],
    larpamd: ["larp-amd"], bogdy: ["victory-bogdy"], justcity: ["JustCity"], xmem: ["VIctory-xmem"], darner: ["Darner"], revictory: ["ReVIctory"],
    rdna3: ["ReVictory-RDNA3"], kestrel: ["kestrel-next"], rx580: ["victory-rx580"], leila: ["Leila"], revive: ["ReVive"], other: ["another emulator"],
  };
  const PLAYED = ["victory", "mandy", "vodka"];
  const $ = (id) => document.getElementById(id);
  const from = $("from"), to = $("to");
  const name = (k) => k === "ps5" ? "PS5" : k === "xbox" ? "Xbox" : EMU[k][0];
  const choice = (k) => k === "xbox" ? "Xbox Series X|S" : k === "other" ? "Another emulator" : name(k);   // as the app calls it
  const open = (f, t) => `Open the app and pick <b>From: ${choice(f)}</b> and <b>To: ${choice(t)}</b>.`;

  function into(t) {
    if (t === "victory") return "In the game press <b>F1</b>, then <b>IMPORT SAVE</b>, and pick the new zip. Restart the game and load your save.";
    if (t === "mandy") return "Close the game. In the Leonida launcher open <b>Saves</b>, press <b>Restore</b>, and pick the new zip.";
    return `Start the game in ${name(t)} and load your save. The saves that were there are backed up first.`;
  }
  function take(f) {
    return f === "other" ? "Choose its save zip or its <code>data</code> folder." : `Your ${name(f)} saves on this PC are found by themselves.`;
  }
  const close = (t) => `Close ${name(t)} and the game, then press <b>Convert</b>.`;

  function plan(f, t) {
    if (f === "ps5" && t === "xbox") return { page: "xbox", steps: [
      "Export your PS5 save <b>decrypted</b> with Garlic Save Manager or garlicsaves.com.",
      "On your Xbox, quit GTA VI. It needs a save in each slot you bring over.",
      `${open(f, t)} Choose the PS5 zip and press <b>Send to Xbox</b>.`],
      warn: "<b>BETA, not tested on a real Xbox yet.</b> Sending replaces saves there. All your Xbox cloud saves are backed up first: keep that zip." };
    if (t === "xbox") return { page: "xbox", steps: [
      "On your Xbox, quit GTA VI. It needs a save in each slot you bring over.",
      `${open(f, t)} ${take(f)}`,
      "Press <b>Send to Xbox</b>, then start GTA VI on the Xbox and load your save."],
      warn: "<b>BETA, not tested on a real Xbox yet.</b> Sending replaces saves there. All your Xbox cloud saves are backed up first: keep that zip." };
    if (f === "xbox" && t === "ps5") return { page: "xbox", steps: [
      "On your Xbox, save in GTA VI, quit the game and wait a minute.",
      "Export your PS5 save <b>decrypted</b>. The app uses it as the template.",
      `${open(f, t)} Choose the PS5 zip, convert, and import the result on your PS5.`],
      warn: "<b>BETA.</b> The files convert correctly, but nobody has loaded one on a real PS5 yet. It only reads your Xbox saves." };
    if (f === "xbox") return { page: "xbox", steps: [
      "On your Xbox, save in GTA VI, quit the game and wait a minute.",
      `Sign in to the Xbox app on this PC. ${open(f, t)} ${close(t)}`,
      into(t)],
      warn: t === "vodka" ? "<b>BETA, but it works.</b> 10 real Xbox saves were moved to VODKA and one was played. It only reads your Xbox saves."
        : "<b>BETA.</b> Moving real Xbox saves was played in VODKA, which uses the same files. It only reads your Xbox saves." };
    if (f === "ps5") return { page: "ps5-to-pc", steps: [
      "Export your PS5 save <b>decrypted</b> with Garlic Save Manager or garlicsaves.com.",
      `${open(f, t)} Choose that zip. ${t === "victory" || t === "mandy" ? "Press <b>Convert</b>." : close(t)}`,
      into(t)], ok: state(t) };
    if (t === "ps5") return { page: "pc-to-ps5", steps: [
      "Export a fresh <b>decrypted</b> save from your PS5. The app uses it as the template.",
      `${open(f, t)} ${take(f)} Choose the PS5 zip and press <b>Convert to PS5</b>.`,
      "Import the result with Garlic Save Manager, or encrypt it on garlicsaves.com for a normal PS5."],
      ok: "<b>Tested on a real PS5.</b> Saves made by this app were loaded and played there with Garlic Save Manager." };
    return { page: "emulator-to-emulator", steps: [
      `${open(f, t)} ${take(f)}`,
      t === "victory" || t === "mandy" ? "Press <b>Convert</b>." : close(t),
      into(t)], ok: state(t) };
  }
  function state(t) {
    if (PLAYED.includes(t)) return `<b>Loaded in the game.</b> Converted saves were loaded in ${name(t)}.`;
    if (t === "other") return "The app only writes there if the saves already in that folder use the same layout.";
    if (t === "darner") return "<b>Checked through JustCity</b>, a Darner build. Not loaded in the game on Darner yet.";
    return `<b>Checked against ${name(t)}'s own save code.</b> Not loaded in the game there yet.`;
  }

  let last = [from.value, to.value];
  function show(changed) {
    if (from.value === to.value) {           // the same on both sides: the other side takes the old value
      const other = changed === from ? to : from;
      other.value = changed === from ? last[0] : last[1];
    }
    last = [from.value, to.value];
    const p = plan(...last);
    $("title").textContent = `${name(last[0])} to ${name(last[1])}`;
    $("steps").innerHTML = p.steps.map((s) => `<li>${s}</li>`).join("");
    $("state").className = p.warn ? "state warn" : "state";
    $("state").innerHTML = `${p.warn || p.ok} <a href="${p.page}.html">Full guide</a>`;
  }
  from.addEventListener("change", () => show(from));
  to.addEventListener("change", () => show(to));
  $("swap").addEventListener("click", () => { [from.value, to.value] = [to.value, from.value]; last = [from.value, to.value]; show(); });
  show();
})();
