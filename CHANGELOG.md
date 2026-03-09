# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.2] - 2026-03-09
### Changed
- Switched the Windows file and folder picker backend from `nfd` to `rfd` so current builds compile cleanly again.
- Improved the XML compatibility fallback used for problematic `.rbxlx` and `.rbxmx` files.

### Fixed
- Fixed export failures on Windows caused by invalid or reserved file and folder names in Roblox instance names.
- Fixed fallback parsing for XML files with broken preamble content before `<roblox>` or stray content after `</roblox>`.
- Fixed release builds on modern Windows toolchains.

## [1.0.1] - 2021-04-11
### Fixed
- Fixed newer builds not being usable.

## [1.0.0] - 2021-01-06
### Added
- Added support for .rbxl and .rbxm, and not just .rbxlx.

### Changed
- Changed file reading mechanism to be one that should be more optimized, increasing read times. You can further increase read times by switching to binary (.rbxl, .rbxm) files instead of using .rbxlx.
