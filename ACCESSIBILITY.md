# Accessibility

The goal is that anyone can move their GTA VI save, even without knowing anything about save files.

## What the apps do for this

- **Simple steps:** each app asks for one thing at a time, explains every step in plain English, and opens the file windows by itself.
- **Clear results:** the result card says in words what happened and what to do next. Errors explain how to fix the problem.
- **Readable text:** white or light text on dark backings, including over the background art.
- **Big targets:** buttons and choices are large and spaced apart.
- **Drag and drop:** you can drop a zip on the window instead of using a file window.
- **Console option:** `gta6save.exe` does the same as the apps in a console window, which works with screen readers that read the console.

## Known limits

- The apps are drawn with egui, so screen readers can't read everything in the app windows yet. Use `gta6save.exe` instead.
- The apps are in English only. Mission names show in your game's language.
- Text size follows Windows' display scaling, but the apps have no separate text size setting.

## Tell us about problems

If something is hard to use for you, please open an [issue](https://github.com/Noamb15/gta6-save-to-anything/issues/new/choose)
and pick **Idea or improvement**. Say what you tried, what got in the way, and what would help.
