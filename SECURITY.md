# Security Policy

## Supported versions

Only the [latest release](https://github.com/Noamb15/gta6-save-to-anything/releases/latest) gets fixes.
Please update before you report a problem.

## What the apps do

- They read your save files and write new zips. They don't upload your saves anywhere, with one exception you have to start yourself:
  if you pick **Xbox (BETA)** as the target, your saves go to your own Xbox cloud, after a backup and a Yes/No question.
- The first time they run, they download `gta6_save_tool.py` (the save keys) from a fixed commit of
  [alfizari/GTA-6-Save-decrypt](https://github.com/alfizari/GTA-6-Save-decrypt) and check its SHA-256 before using it.
- The `.exe` files on the Releases page are built from this repo. Each release lists their SHA-256, so you can check your download.
  The apps aren't code-signed, which is why Windows shows "Windows protected your PC".

## Reporting a vulnerability

If you find a security problem (for example a way a crafted save or zip could harm someone's PC), **please don't post the details in a public issue**.

- Use GitHub's **[Report a vulnerability](https://github.com/Noamb15/gta6-save-to-anything/security/advisories/new)** form, if it's available, or
- send a direct message to [@BusiNoam on X](https://x.com/BusiNoam) and say you found a security problem.

You'll get an answer as soon as possible. Once it's fixed, you'll be credited in the release notes if you want.
