//! The converter on the website, run by site/convert.js with the person's files in memory. See gta6save::web.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    gta6save::web::main(&args);
}
