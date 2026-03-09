# rbxlx-to-rojo

Convert existing Roblox place or model files into a Rojo-compatible project.

`rbxlx-to-rojo` reads `.rbxl`, `.rbxlx`, `.rbxm`, and `.rbxmx` files, extracts script-bearing instances, and generates a project folder with a `src` tree plus a `default.project.json`.

![Generated project example](assets/folders.png)

## Features

- Supports Roblox place and model files in both binary and XML formats.
- Generates a Rojo-style project structure from existing games.
- Preserves script metadata such as `RunContext` where applicable.
- Creates `default.project.json` automatically.
- Writes a `rbxlx-to-rojo.log` file for easier troubleshooting.
- Sanitizes invalid Windows file and folder names before writing to disk.
- Retries problematic `.rbxlx` and `.rbxmx` files with an XML cleanup fallback.

## Windows filename safety

Roblox instances can contain names that are valid in Studio but invalid on Windows. This tool now renames those paths automatically while keeping the project export usable.

Examples:

- `Who?` becomes `Who_`
- `CON` becomes `_CON`
- Names that collide after sanitization receive suffixes like `~1`, `~2`

This prevents crashes caused by invalid Windows paths during export.

## Requirements

- A Roblox place or model file with scripts you want to export.
- A Rojo version that can open projects from `default.project.json`.

## Download

Download the latest build from this repository's GitHub Releases page.

## Credits

This repository is based on the original `rbxlx-to-rojo` project created by Kampfkarren.

Original repository:

- https://github.com/rojo-rbx/rbxlx-to-rojo

This fork keeps that original work as the base and adds fixes and maintenance on top of it.

## Usage

### Interactive mode

1. Run `rbxlx-to-rojo.exe`.
2. Select your `.rbxl`, `.rbxlx`, `.rbxm`, or `.rbxmx` file.
3. Select the folder where the Rojo project should be created.
4. Wait for the conversion to finish.

The tool creates a new folder named after the input file and places the generated project inside it.

### Command line mode

You can also pass paths directly:

```powershell
rbxlx-to-rojo.exe <place-file> <output-folder>
```

Example:

```powershell
rbxlx-to-rojo.exe C:\Games\MyPlace.rbxlx C:\Exports
```

This creates:

```text
C:\Exports\MyPlace
```

Inside that folder you will find:

- `src\`
- `default.project.json`
- generated `.luau` and `.meta.json` files

## Building from source

```powershell
cargo build --release --features cli
```

The compiled executable will be written to:

```text
target\release\rbxlx-to-rojo.exe
```

## Notes

- Binary files (`.rbxl` and `.rbxm`) usually load faster than XML files.
- If XML decoding fails, the tool retries with a compatibility cleanup pass that strips known-problematic tags and trims broken content around the main `<roblox>` document.
- The export focuses on instances that contain scripts or have scripted descendants.

## License

This project is available under the Mozilla Public License 2.0. See [LICENSE.md](LICENSE.md) for details.
