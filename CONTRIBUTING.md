# Contributing

Thanks for wanting to help! Bug reports, tested saves and code are all welcome.

## Reporting a problem

Open an [issue](https://github.com/Noamb15/gta6-save-to-anything/issues/new/choose) and pick **Save problem**. Please include:

- which app you used (**PS5-save-to-Victory**, **Victory-save-to-PS5**, or **gta6save**) and its version
- the full text from **Show details** in the app (or the command line output)
- where your PS5 save came from (Garlic Save Manager, garlicsaves.com, something else) and the game's title ID (e.g. `PPSA38500`)

**Don't upload saves or account IDs in public issues** unless you're fine with everyone seeing them.

## Telling us it worked

Tried something new, like a normal PS5 with garlicsaves.com or a different game version? Open an issue with **It worked!** so others know.

## Changing the code

The code is Rust. You need [Rust](https://rustup.rs/) on Windows.

```
cargo build --release
```

The apps and `gta6save.exe` end up in `target/release`. See **How it works** and **Build it yourself** in the [README](README.md).

Before you open a pull request:

1. Keep changes small and focused, one fix or feature per pull request.
2. Test with real saves: convert both ways, and check that the saves still load in the game if you can.
3. Run `cargo build --release` with no warnings.
4. Never add game files, code from `gta6_save_tool.py` (it has no license), or anyone's saves to the repo.
5. Write the README in simple English: short sentences that people new to save tools can follow.

By contributing, you agree that your code is released under the [MIT License](LICENSE).
