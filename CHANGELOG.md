
## [0.3.4](https://github.com/QaidVoid/zenity-rs/compare/v0.3.3...v0.3.4) - 2026-12-22

### Added

- *(list)* Confirm a row on double-click ([#75](https://github.com/QaidVoid/zenity-rs/pull/75)) - ([6c63c29](https://github.com/QaidVoid/zenity-rs/commit/6c63c295eba07b0fb9116b4eccc08c88a2b6aa5d))
- *(x11)* Honor --attach and --modal ([#77](https://github.com/QaidVoid/zenity-rs/pull/77)) - ([dcc114f](https://github.com/QaidVoid/zenity-rs/commit/dcc114f4480344310c0d347a6f7508d581f34bca))

### Fixed

- *(file-select)* Move rather than toggle with arrows in --multiple ([#76](https://github.com/QaidVoid/zenity-rs/pull/76)) - ([ebf8e83](https://github.com/QaidVoid/zenity-rs/commit/ebf8e8394a620e4078bc281a7738e16129865f5c))
- *(file-select)* Open a typed folder name instead of saving to it ([#73](https://github.com/QaidVoid/zenity-rs/pull/73)) - ([0de00d3](https://github.com/QaidVoid/zenity-rs/commit/0de00d3cb1d61f40e58b7eb9299ce7d95548cc84))
- *(file-select)* Ask before replacing an existing file on save ([#72](https://github.com/QaidVoid/zenity-rs/pull/72)) - ([c4ea6cb](https://github.com/QaidVoid/zenity-rs/commit/c4ea6cbf6542bdc3e218a3e70428d2784ce3b109))
- *(file-select)* Pick the row under the pointer when clicking ([#69](https://github.com/QaidVoid/zenity-rs/pull/69)) - ([4326712](https://github.com/QaidVoid/zenity-rs/commit/4326712176f52ec07a2692c0aed7cb2a58a6e4b0))
- *(file-select)* Open directories on double-click in multiple mode - ([2366043](https://github.com/QaidVoid/zenity-rs/commit/2366043d1ab490422ec46d03e16702673612fb77))
- *(ui)* Track the hovered row after scrolling and month changes ([#71](https://github.com/QaidVoid/zenity-rs/pull/71)) - ([3413849](https://github.com/QaidVoid/zenity-rs/commit/3413849b21562dd94f1729e3a4f4b3014e04dc6b))
- *(ui)* Handle every queued input event ([#70](https://github.com/QaidVoid/zenity-rs/pull/70)) - ([70e50e9](https://github.com/QaidVoid/zenity-rs/commit/70e50e97579cf23aea32c01fbfe43c1d474a68ee))
- Honor --ok-label and --cancel-label in every dialog ([#74](https://github.com/QaidVoid/zenity-rs/pull/74)) - ([99da307](https://github.com/QaidVoid/zenity-rs/commit/99da3075bfe0fc650cbc246de551bd29e1e3b40e))

## [0.3.3](https://github.com/QaidVoid/zenity-rs/compare/v0.3.2...v0.3.3) - 2026-11-20

### Fixed

- *(wayland)* Set cursor on pointer enter with the enter serial ([#64](https://github.com/QaidVoid/zenity-rs/pull/64)) - ([1eca5f0](https://github.com/QaidVoid/zenity-rs/commit/1eca5f04e7a80d778b64175b80743e7eda7f93ea))

### Other

- Drop --no-rosegment from loongarch64 zig cc links ([#66](https://github.com/QaidVoid/zenity-rs/pull/66)) - ([5ace06d](https://github.com/QaidVoid/zenity-rs/commit/5ace06d2e7404870a3025fe58dde9c013ae2c0bf))

## [0.3.2](https://github.com/QaidVoid/zenity-rs/compare/v0.3.1...v0.3.2) - 2026-11-18

### Added

- Add --app-id, --class and --name window identity options ([#60](https://github.com/QaidVoid/zenity-rs/pull/60)) - ([fa6672a](https://github.com/QaidVoid/zenity-rs/commit/fa6672ae3553ed4d9bb27a9183318f1be7a05171))

### Other

- Add fmt, clippy, test and MSRV checks - ([c14472b](https://github.com/QaidVoid/zenity-rs/commit/c14472be2ef25f95ad0db093300eee922e75f6b0))

## [0.3.1](https://github.com/QaidVoid/zenity-rs/compare/v0.3.0...v0.3.1) - 2026-11-14

### Fixed

- *(backend)* Let dialogs handle Escape themselves - ([f87d031](https://github.com/QaidVoid/zenity-rs/commit/f87d031b9afb5a261342f8a8bf6949e4e6d9afde))
- *(backend)* Only use Wayland when the env names a compositor - ([6838132](https://github.com/QaidVoid/zenity-rs/commit/6838132a3358d10644e048e540fc416374377f05))
- *(x11)* Fall back to layout names when the keymap fails to load ([#57](https://github.com/QaidVoid/zenity-rs/pull/57)) - ([ed4ce92](https://github.com/QaidVoid/zenity-rs/commit/ed4ce926a1915519812302fb15ee9a8d6d3e1235))

### Other

- *(deps)* Upgrade to latest and raise MSRV to 1.95 - ([c88e103](https://github.com/QaidVoid/zenity-rs/commit/c88e103bdbfa82c6fa06ccc77e894bdd7956f937))

## [0.3.0](https://github.com/QaidVoid/zenity-rs/compare/v0.2.15...v0.3.0) - 2026-09-09

### Added

- *(progress)* Expose the cancel flag to worker code - ([8e07be8](https://github.com/QaidVoid/zenity-rs/commit/8e07be8cd243fd26885142ccaa223c62b580f1bc))
- *(progress)* Add spawn() to drive dialogs in-process - ([ab0b746](https://github.com/QaidVoid/zenity-rs/commit/ab0b7464e2664a851c9cfd379ee6b48f50535493))

### Fixed

- *(cli)* Honor --timeout in the file dialog - ([b0dd376](https://github.com/QaidVoid/zenity-rs/commit/b0dd37647f85413cbd56a19ad1f9b1782d4f805c))
- *(cli)* Use one error code and show help when bare - ([cfe6119](https://github.com/QaidVoid/zenity-rs/commit/cfe6119ef3e35e43f34b99d0dc1b504a48b61ac7))
- *(cli)* Match zenity on usage errors and --timeout - ([1f720dc](https://github.com/QaidVoid/zenity-rs/commit/1f720dc05d1effbc54b1eab891b62cbf2b3e3760))
- *(progress)* Elide over-long status text instead of clipping - ([9f23eae](https://github.com/QaidVoid/zenity-rs/commit/9f23eae1b1e91d18d40b7b150c7492dc1add237c))
- *(progress)* Drain pending events so Cancel is clickable - ([d9aa7aa](https://github.com/QaidVoid/zenity-rs/commit/d9aa7aa64b89741657ff50bbfa4a7d7769653d03))

### Other

- *(file-select)* Move the fs test module to the end - ([05f2dfb](https://github.com/QaidVoid/zenity-rs/commit/05f2dfb39dcad85ec2bca599723c4c826bf968da))
- *(file-select)* Lift the drawing out of show() - ([ef8c5e8](https://github.com/QaidVoid/zenity-rs/commit/ef8c5e8f6ee9683c8523cd7b27ca745ae0e64d26))
- *(file-select)* Fold browser state into one struct - ([fc25a3d](https://github.com/QaidVoid/zenity-rs/commit/fc25a3d232a264812ec1a7bff8c3c76a24a55aca))
- *(file-select)* Split helpers out of the dialog module - ([f07c65b](https://github.com/QaidVoid/zenity-rs/commit/f07c65b701ae844ab11712952932d8d2f7abebba))
- *(list)* Stop holding a canvas for every cell - ([0bfd933](https://github.com/QaidVoid/zenity-rs/commit/0bfd933cf5a2b2f8c79372c5b32ab74b46d1a57f))
- Fix build commands that never worked on stable - ([9bc978f](https://github.com/QaidVoid/zenity-rs/commit/9bc978fa364178a394be7c190de24291c6e919f1))

## [0.2.15](https://github.com/QaidVoid/zenity-rs/compare/v0.2.14...v0.2.15) - 2026-09-05

### Fixed

- *(ui)* Stop window drags from stealing widget presses - ([3e34e3b](https://github.com/QaidVoid/zenity-rs/commit/3e34e3bb7ca1bf9c97569fcdf3ae83cadce24aeb))

### Other

- *(ui)* Share the OK/Cancel button row layout - ([6fcfc60](https://github.com/QaidVoid/zenity-rs/commit/6fcfc609ad2cccb583bafcc456dcb37936e21517))
- *(ui)* Share scrollbar thumb geometry - ([0f48c51](https://github.com/QaidVoid/zenity-rs/commit/0f48c510d2af64eae26d8af36e0783fb648639ec))
- Allow stable builds, keep immediate-abort in CI - ([0bf66ca](https://github.com/QaidVoid/zenity-rs/commit/0bf66cac780f003537d3f3156474964597ca49a4))

## [0.2.14](https://github.com/QaidVoid/zenity-rs/compare/v0.2.13...v0.2.14) - 2026-09-03

### Fixed

- *(backend)* Compile with only the wayland feature - ([db04b18](https://github.com/QaidVoid/zenity-rs/commit/db04b18e09c65d69ffb8af96f1fbcaf7d66119df))
- *(calendar)* Clamp day to month and scale header hit-testing - ([efde950](https://github.com/QaidVoid/zenity-rs/commit/efde950048c836c8437b9dd43d75b4b4b59efd3f))
- *(cli)* Keep default buttons and forms field order - ([806a64d](https://github.com/QaidVoid/zenity-rs/commit/806a64dc4b84ff0dd68ea29d67ac4c8156eba911))
- *(file-select)* Fix OK on folders, multiple dirs and min size - ([ac4c604](https://github.com/QaidVoid/zenity-rs/commit/ac4c604c43284576022e33835334a893397ebc07))
- *(progress)* Stop spinning after stdin closes - ([dff367a](https://github.com/QaidVoid/zenity-rs/commit/dff367a58a0f285912dd2f6e6393fa60e8652619))
- *(render)* Remember which font serves each fallback char - ([6e7e989](https://github.com/QaidVoid/zenity-rs/commit/6e7e98925fae4eba2c370a2e636b38c9b3e0f787))
- *(scale)* Reject --min-value above --max-value - ([ca9bb2c](https://github.com/QaidVoid/zenity-rs/commit/ca9bb2cf3eb46eb537b74d305a4a0b788ca0762d))
- *(text-input)* Scroll with the caret and honor the scale - ([a940fee](https://github.com/QaidVoid/zenity-rs/commit/a940feeee3a8e125377d9bae7f24e0c66d514bb1))
- *(x11)* Honor NumLock, AltGr and the active XKB layout - ([5fd4db3](https://github.com/QaidVoid/zenity-rs/commit/5fd4db30270ffe04b665d1c5973bc8eb813b99e5))

### Other

- *(text-info)* Wrap lines in log time and render lazily - ([aa3dbcf](https://github.com/QaidVoid/zenity-rs/commit/aa3dbcf3e5751ca2d00c22e6a774620c22521aee))
- Add support for `riscv64`, `loongarch64`, `ppc64` and `ppc64le` ([#50](https://github.com/QaidVoid/zenity-rs/pull/50)) - ([5a91b70](https://github.com/QaidVoid/zenity-rs/commit/5a91b70a419f9b7c63a88af49c89b7bb6a1eb9df))

## [0.2.13](https://github.com/QaidVoid/zenity-rs/compare/v0.2.12...v0.2.13) - 2026-09-03

### Other

- Add `--window-icon` as alias of `--icon` ([#48](https://github.com/QaidVoid/zenity-rs/pull/48)) - ([ff04a7a](https://github.com/QaidVoid/zenity-rs/commit/ff04a7a0ef280d3655d97003bf137f18e79e0b07))

## [0.2.12](https://github.com/QaidVoid/zenity-rs/compare/v0.2.11...v0.2.12) - 2026-08-24

### Added

- *(file-selection)* Redesign the dialog - ([ac8813a](https://github.com/QaidVoid/zenity-rs/commit/ac8813aa6b2a4be1625b250292e0745621258493))
- *(input)* Select text with the mouse and keyboard - ([5e64067](https://github.com/QaidVoid/zenity-rs/commit/5e640675f0466560b4ac141082bfac02661aaf15))
- Add drawing primitives and theme tokens - ([cced637](https://github.com/QaidVoid/zenity-rs/commit/cced63792e0dffd68cdf09ab9bd0a16be85d5125))

### Fixed

- *(wayland)* Try the cursor names themes actually ship - ([46f7592](https://github.com/QaidVoid/zenity-rs/commit/46f7592ee35b8c8de3f956ac3cd99da11b1ce23a))
- Render list rows when no --column is given - ([f92868c](https://github.com/QaidVoid/zenity-rs/commit/f92868cf52e1d71d3de29de25546287048383a09))
- Size list box from window instead of row count - ([cb4dcab](https://github.com/QaidVoid/zenity-rs/commit/cb4dcab1584b1003424a436444530cb495b272c0))

### Other

- Fix clippy issues - ([b59a19e](https://github.com/QaidVoid/zenity-rs/commit/b59a19eb61588bd35abfb4c4515221c5b0781a1b))

## [0.2.11](https://github.com/QaidVoid/zenity-rs/compare/v0.2.10...v0.2.11) - 2026-08-21

### Fixed

- Correct flipped return with --extra-button dialogs ([#45](https://github.com/QaidVoid/zenity-rs/pull/45)) - ([405045c](https://github.com/QaidVoid/zenity-rs/commit/405045cbad8551005746779fc2deae9e336908e5))

### Other

- Share window setup across dialogs - ([7c4822e](https://github.com/QaidVoid/zenity-rs/commit/7c4822e05e426d01161493a5a4653ad6dcf2beb9))
- Drop unused error channel from result handlers - ([6b37240](https://github.com/QaidVoid/zenity-rs/commit/6b37240086d589fbb3e0792a23c65eb4746ce14a))
- Format list.rs with rustfmt - ([ad3ba72](https://github.com/QaidVoid/zenity-rs/commit/ad3ba72576cafaadac465417437fbf0bd5d5027f))
- Collapse duplicated message dialog arms - ([fc396c0](https://github.com/QaidVoid/zenity-rs/commit/fc396c08691d76882aff217b299b9d4aea565139))
- Add badges - ([091fb53](https://github.com/QaidVoid/zenity-rs/commit/091fb53f1c0ddcd250e93c2113dc646c7feca439))

## [0.2.10](https://github.com/QaidVoid/zenity-rs/compare/v0.2.9...v0.2.10) - 2026-07-08

### Added

- Support `--hide-header` flag ([#42](https://github.com/QaidVoid/zenity-rs/pull/42)) - ([b5c8174](https://github.com/QaidVoid/zenity-rs/commit/b5c8174a17f41ba0fd9ffee5955b0e542755e17c))

## [0.2.9](https://github.com/QaidVoid/zenity-rs/compare/v0.2.8...v0.2.9) - 2026-06-20

### Added

- *(file_select)* Make breadcrumb path clickable - ([31e7907](https://github.com/QaidVoid/zenity-rs/commit/31e7907496649355a62573b72f090858fdef6266))

### Fixed

- *(file_select)* Preserve history on back/forward nav - ([40d49af](https://github.com/QaidVoid/zenity-rs/commit/40d49af1293ba966969dae8f05e8af1b61d77d17))
- *(file_select)* Elide popup items that overflow the width - ([7be48c2](https://github.com/QaidVoid/zenity-rs/commit/7be48c2a3af14eeff4bd7406d61dbc8350f6eb6e))
- *(file_select)* Redraw on input focus change - ([ea5a060](https://github.com/QaidVoid/zenity-rs/commit/ea5a0604b3eaf22165408bd5f0a8c4d8f73cdc71))
- *(file_select)* Honor --filename for initial dir and preselection - ([fc1e342](https://github.com/QaidVoid/zenity-rs/commit/fc1e342935f0ffc3507b343123f18d7513953c95))

### Other

- Cache text/chrome and add damage tracking for list dialog ([#40](https://github.com/QaidVoid/zenity-rs/pull/40)) - ([fe187b3](https://github.com/QaidVoid/zenity-rs/commit/fe187b317d7122101a43448b01d8023f6f92bb0f))

## [0.2.8](https://github.com/QaidVoid/zenity-rs/compare/v0.2.7...v0.2.8) - 2026-06-01

### Fixed

- Use localtime for current date ([#38](https://github.com/QaidVoid/zenity-rs/pull/38)) - ([cc699bb](https://github.com/QaidVoid/zenity-rs/commit/cc699bbe34f6ef4696ca07d3dee3cf7683ab25b5))

## [0.2.7](https://github.com/QaidVoid/zenity-rs/compare/v0.2.6...v0.2.7) - 2026-05-18

### Added

- Read dialog text from stdin when --text is omitted ([#36](https://github.com/QaidVoid/zenity-rs/pull/36)) - ([8b22e43](https://github.com/QaidVoid/zenity-rs/commit/8b22e43cf912bf638e378b85da14b942ad344018))

## [0.2.6](https://github.com/QaidVoid/zenity-rs/compare/v0.2.5...v0.2.6) - 2026-03-29

### Fixed

- Add hard wrap for long words in text renderer - ([870fe66](https://github.com/QaidVoid/zenity-rs/commit/870fe66fa7fcab361a0fb4536af67f1fd74ee361))

### Other

- Fix msrv - ([bf117a2](https://github.com/QaidVoid/zenity-rs/commit/bf117a27b9aaeb2aec832a086204b725267075e3))

## [0.2.5](https://github.com/QaidVoid/zenity-rs/compare/v0.2.4...v0.2.5) - 2026-02-28

### Added

- Add Enter key support to message dialog - ([cfbff6b](https://github.com/QaidVoid/zenity-rs/commit/cfbff6b5c3a68e255893ff2944f6305be99a747d))

### Fixed

- Guard against division by zero in point_in_triangle - ([ff0dbe0](https://github.com/QaidVoid/zenity-rs/commit/ff0dbe0bb0f8394aac6a13f2740183ea9b3865bb))
- Add Escape key handling to entry dialog - ([d7eaca2](https://github.com/QaidVoid/zenity-rs/commit/d7eaca2d675766dde83ddb319346f9d009768658))
- Change Closed exit code from 255 to 1 across all dialog types - ([1ebf0b7](https://github.com/QaidVoid/zenity-rs/commit/1ebf0b7734bc6d9f5edcb762d64cee467f6f7843))

### Other

- Use shared layout constants in remaining dialog types - ([e9cac03](https://github.com/QaidVoid/zenity-rs/commit/e9cac038691078dd2d55162dc04ed5ae36f9682b))
- Replace magic numbers with named constants in file select dialog - ([a214e81](https://github.com/QaidVoid/zenity-rs/commit/a214e817168fefbb12611c7e1a592c5d1aa76426))
- Replace magic numbers with named constants in calendar dialog - ([7496dc3](https://github.com/QaidVoid/zenity-rs/commit/7496dc39e6f17f06954110111dffb37aecc6e45f))
- Replace magic numbers with named constants in forms dialog - ([180fc97](https://github.com/QaidVoid/zenity-rs/commit/180fc971cdf997eef0cc741c926ccfaccefeb2f9))
- Add shared layout constants and use them in entry dialog - ([d59c855](https://github.com/QaidVoid/zenity-rs/commit/d59c855586b6fb15a1ba29b602224f6ddf25da16))
- Consolidate duplicated key constants into ui/mod.rs - ([c745bf7](https://github.com/QaidVoid/zenity-rs/commit/c745bf7ca82c5438defbc9c90155d6a5eb639eca))

## [0.2.4](https://github.com/QaidVoid/zenity-rs/compare/v0.2.3...v0.2.4) - 2026-02-28

### Fixed

- Handle Escape key in message dialogs and return exit code 1 for close - ([42d5395](https://github.com/QaidVoid/zenity-rs/commit/42d53956189d84f4125202607cd257cf270597c0))
- Correct reversed Yes/No exit codes in message dialog - ([0e4b695](https://github.com/QaidVoid/zenity-rs/commit/0e4b69573ff55be810702f8aa7e0c533e25f2344))

### Other

- Bump rust version - ([0709952](https://github.com/QaidVoid/zenity-rs/commit/0709952cfdd9707c282a5758670d850783c25769))

## [0.2.3](https://github.com/QaidVoid/zenity-rs/compare/v0.2.2...v0.2.3) - 2026-02-22

### Added

- Add window drag support to all dialog types - ([1adf70c](https://github.com/QaidVoid/zenity-rs/commit/1adf70c7c9f93439a58c5f14f446164455f53e36))

### Fixed

- Clear hovered_entry on cursor move in file selection - ([1f884ec](https://github.com/QaidVoid/zenity-rs/commit/1f884ece2a087136b124f841a28d71462b588747))
- Use contains matching for search completion popup - ([3fccb3a](https://github.com/QaidVoid/zenity-rs/commit/3fccb3a2b9821d2f80a6f78176e647bf2bc4db7b))
- Lower base font size ([#28](https://github.com/QaidVoid/zenity-rs/pull/28)) - ([3ea15bc](https://github.com/QaidVoid/zenity-rs/commit/3ea15bc509753ccd12b389827bb1c2387cf95a87))

## [0.2.2](https://github.com/QaidVoid/zenity-rs/compare/v0.2.1...v0.2.2) - 2026-02-20

### Added

- Implement client-side key repeat for Wayland backend - ([1d80a69](https://github.com/QaidVoid/zenity-rs/commit/1d80a698b19548844aea27d789b3fc67247db61d))
- Add tab-completion with popup for file selection inputs - ([eacc6d4](https://github.com/QaidVoid/zenity-rs/commit/eacc6d435915dd3f4eb42ae7beda2e370f91ef0c))
- Add filename entry input to file selection save mode - ([fde4549](https://github.com/QaidVoid/zenity-rs/commit/fde4549a0d21e5d02f5d477afbf8e9d3e3ef5316))
- Support FONTCONFIG_FILE and FONTCONFIG_PATH env vars - ([e3669ae](https://github.com/QaidVoid/zenity-rs/commit/e3669ae8a1941346d8b93fd1003591116720d1f3))
- Implement system font discovery and color emoji support - ([1a399ef](https://github.com/QaidVoid/zenity-rs/commit/1a399ef9c0e31e748f99a16312dbcbc4f91d7c08))

### Fixed

- Account for trailing spaces in text rendering width - ([01da9dd](https://github.com/QaidVoid/zenity-rs/commit/01da9dd576498ffe601ab3898d40a8ebd51082ca))

## [0.2.1](https://github.com/QaidVoid/zenity-rs/compare/v0.2.0...v0.2.1) - 2026-02-05

### Other

- Print version without prefix - ([641c394](https://github.com/QaidVoid/zenity-rs/commit/641c394246cc5fc0078a35872d6fc6ade3d97387))

## [0.2.0](https://github.com/QaidVoid/zenity-rs/compare/v0.1.12...v0.2.0) - 2026-02-04

### Added

- Add --confirm-overwrite flag for compatibility - ([8b9d2a3](https://github.com/QaidVoid/zenity-rs/commit/8b9d2a3cf6714f55550ad3b69fcf64a962e3c5b2))
- Improve button layout and reduce default dialog size - ([24ba3ea](https://github.com/QaidVoid/zenity-rs/commit/24ba3ea4fdeba653a223701a3fe5a4839a7a895d))
- Add support for --switch, --extra-button, --icon - ([583fd72](https://github.com/QaidVoid/zenity-rs/commit/583fd72fb2ae99cf4505901de74d73520092373f))

### Other

- Improve help text alignment - ([a446a13](https://github.com/QaidVoid/zenity-rs/commit/a446a13369ec0c8b236d170714148ca6af65bcb0))

## [0.1.12](https://github.com/QaidVoid/zenity-rs/compare/v0.1.11...v0.1.12) - 2026-02-04

### Fixed

- Caps lock not working in x11 ([#23](https://github.com/QaidVoid/zenity-rs/pull/23)) - ([730a3ba](https://github.com/QaidVoid/zenity-rs/commit/730a3ba9c79493282200f27ea21bcffa92ccb1f9))
- Position text below title - ([4fdcb9a](https://github.com/QaidVoid/zenity-rs/commit/4fdcb9a4b15bacea3fcceabadacf35821f84bfa1))

### Other

- Update dependencies - ([96f96d3](https://github.com/QaidVoid/zenity-rs/commit/96f96d37bae0ec85f59fa89ec0152d633c768ded))
- Fix clippy issues - ([a227e2f](https://github.com/QaidVoid/zenity-rs/commit/a227e2fa3b33eb24d2a979a773343f920439ec30))

## [0.1.11](https://github.com/QaidVoid/zenity-rs/compare/v0.1.10...v0.1.11) - 2026-01-31

### Added

- Add title rendering and column improvements to list dialog - ([4397975](https://github.com/QaidVoid/zenity-rs/commit/4397975fae449d3bebe1ebcf134b9ce7ced84c4c))
- Improve scrollbar interaction and prevent click-through - ([c41e62f](https://github.com/QaidVoid/zenity-rs/commit/c41e62f33a6fb5a5db8ea967615fe15f8aef4950))

## [0.1.10](https://github.com/QaidVoid/zenity-rs/compare/v0.1.9...v0.1.10) - 2026-01-31

### Added

- Add scrollbar thumb drag to text-info and file-select - ([d2cc021](https://github.com/QaidVoid/zenity-rs/commit/d2cc021ca5e61b04e58a6c004e762b1931aef11d))
- Add scrollbar thumb dragging - ([61a6895](https://github.com/QaidVoid/zenity-rs/commit/61a6895a3181276ae6489b7ec119119637759fe3))
- Add stdin support for list dialog - ([84ff3f7](https://github.com/QaidVoid/zenity-rs/commit/84ff3f7d2efad336eacef790c106bf7b9c3b06ad))

### Fixed

- Increase spacing between text and buttons in text-info dialog - ([1a06038](https://github.com/QaidVoid/zenity-rs/commit/1a0603830f9eae211a5397f3c0bdde129fb21a98))
- Render title on text-info - ([51a6254](https://github.com/QaidVoid/zenity-rs/commit/51a6254fb1e888bb97a9d8b65b56647f57b518c9))
- Clear scrollbar thumb drag state on rapid release - ([918610a](https://github.com/QaidVoid/zenity-rs/commit/918610a8d1747bce4112ab030f5409ea473ea0b3))

### Other

- Update build command - ([a43d42a](https://github.com/QaidVoid/zenity-rs/commit/a43d42a4b003d8c00287e1abb83ca05f837efb15))

## [0.1.9](https://github.com/QaidVoid/zenity-rs/compare/v0.1.8...v0.1.9) - 2026-01-29

### Added

- Show mounted drives in file selector - ([c529bc5](https://github.com/QaidVoid/zenity-rs/commit/c529bc5841fabc6b7c475706b52e3e3ae3d1b964))

### Fixed

- Prevent breadcrumb overflow in file selector - ([ed819e6](https://github.com/QaidVoid/zenity-rs/commit/ed819e6f81c3dae55c2b425ec5bbbd7441f49e2c))
- Wrap text in entry and forms dialogs - ([72fb1ca](https://github.com/QaidVoid/zenity-rs/commit/72fb1ca74842b5274b973823be51cfef992b2cb2))

### Other

- Use /run/mount/utab instead of /proc/mounts - ([f1916d5](https://github.com/QaidVoid/zenity-rs/commit/f1916d5a8cad5eeb2cb8cae80c79740270fe47b5))

## [0.1.8](https://github.com/QaidVoid/zenity-rs/compare/v0.1.7...v0.1.8) - 2026-01-23

### Fixed

- Backend selection bug when WAYLAND_DISPLAY is set - ([c397c8b](https://github.com/QaidVoid/zenity-rs/commit/c397c8b2426691e680302d244c2ee36890c7f780))

## [0.1.7](https://github.com/QaidVoid/zenity-rs/compare/v0.1.6...v0.1.7) - 2026-01-23

### Added

- Support multiple patterns and named file filters - ([7ad187b](https://github.com/QaidVoid/zenity-rs/commit/7ad187b8931f2adfbf4f05d64d735fea781c6568))
- Add --no-wrap option - ([a8b13e3](https://github.com/QaidVoid/zenity-rs/commit/a8b13e3b1ee5498a904440f22b96d8c1810bcbe7))

## [0.1.6](https://github.com/QaidVoid/zenity-rs/compare/v0.1.5...v0.1.6) - 2026-01-23

### Added

- Add --multiple to list and fix modifier state tracking - ([d825911](https://github.com/QaidVoid/zenity-rs/commit/d825911ed208072ae61286602876fcd374ad7721))
- Add --separator support for list - ([04f6f10](https://github.com/QaidVoid/zenity-rs/commit/04f6f109b710bea552a9714823b51af5312fa509))

### Fixed

- Share same separator with different options - ([299e2f8](https://github.com/QaidVoid/zenity-rs/commit/299e2f876b03f3673675da7345cbb917a6e099d6))
- Traverse symlink for metadata - ([eaff044](https://github.com/QaidVoid/zenity-rs/commit/eaff044f0ffe040700590c54eab373ad00e70ed6))

## [0.1.5](https://github.com/QaidVoid/zenity-rs/compare/v0.1.4...v0.1.5) - 2026-01-23

### Added

- Add --multiple and --separator options for file selection dialog - ([fd58857](https://github.com/QaidVoid/zenity-rs/commit/fd588570f062709516184bfdeae43e78ba672009))
- Add --file-filter option for file selection dialog - ([ec94246](https://github.com/QaidVoid/zenity-rs/commit/ec9424611f5c28eb68776f6afa7aa106d46ec7c0))
- Add dialog borders and subtle shadow - ([7b6485f](https://github.com/QaidVoid/zenity-rs/commit/7b6485fc7b6c2cad8fea96e0546e6b7bc9a7c517))

### Fixed

- Improve wayland detection ([#11](https://github.com/QaidVoid/zenity-rs/pull/11)) - ([3ad3c2d](https://github.com/QaidVoid/zenity-rs/commit/3ad3c2df06cdb49d806bb83c7528fb3b917bfbd3))
- Make entry dialog respect custom width/height parameters - ([072c358](https://github.com/QaidVoid/zenity-rs/commit/072c358b2d5f15ca517bcd12d7f8b1173688c02d))
- Make default calendar title same as gtk zenity ([#9](https://github.com/QaidVoid/zenity-rs/pull/9)) - ([dd0f89c](https://github.com/QaidVoid/zenity-rs/commit/dd0f89c37e23eb34bbe161cfec7596d0fb06f68d))

## [0.1.4](https://github.com/QaidVoid/zenity-rs/compare/v0.1.3...v0.1.4) - 2026-01-21

### Fixed

- Set wayland appid as zenity - ([b735560](https://github.com/QaidVoid/zenity-rs/commit/b735560cad6baf30c2b6fd7738ec2a2bed80feac))
- Use display_rows for col_widths calculation when columns are hidden - ([176fa91](https://github.com/QaidVoid/zenity-rs/commit/176fa91a9c415d85f9c6f70c4b0b1f1b54561ca9))

### Other

- Make window class same as original zenity ([#7](https://github.com/QaidVoid/zenity-rs/pull/7)) - ([b85f389](https://github.com/QaidVoid/zenity-rs/commit/b85f3897073021a11bf7dc4ee81f50d411f1d40f))
- Remove truncation logic in list - ([076dd69](https://github.com/QaidVoid/zenity-rs/commit/076dd696a9949e5016bf420d9c41f83f9a4a04ce))

## [0.1.3](https://github.com/QaidVoid/zenity-rs/compare/v0.1.2...v0.1.3) - 2026-01-21

### Fixed

- Fix cursor theme when switching from I beam ([#6](https://github.com/QaidVoid/zenity-rs/pull/6)) - ([ffbc51e](https://github.com/QaidVoid/zenity-rs/commit/ffbc51e149fbcdd079c6008bc60cd9428055e7c2))

### Other

- Add --no-cancel and --time-remaining on progress - ([ddddb11](https://github.com/QaidVoid/zenity-rs/commit/ddddb11aca5ccdc5dfec981479589b2a3a49f17a))
- Add --auto-kill option to progress dialog - ([1e29c63](https://github.com/QaidVoid/zenity-rs/commit/1e29c63d5e317caf8a97a5bbd78909eaa5560291))
- Add horizontal scrolling and text clipping to list dialog - ([d09eab0](https://github.com/QaidVoid/zenity-rs/commit/d09eab04cab4fa741cf930c604e9e0027b71e416))
- Format code - ([f99f51b](https://github.com/QaidVoid/zenity-rs/commit/f99f51bce3c6b36672d1ed2992cabe2e1e3f4b3e))
- Ignore --modal flag for zenity compatibility - ([be82f30](https://github.com/QaidVoid/zenity-rs/commit/be82f3068ec461a24ed3eedc2e8f9a64d4b6ad7b))

## [0.1.2](https://github.com/QaidVoid/zenity-rs/compare/v0.1.1...v0.1.2) - 2026-01-19

### Other

- Fix --hide-column index for radiolist/checklist mode - ([4cf13e9](https://github.com/QaidVoid/zenity-rs/commit/4cf13e9fd5967fc10ff50307dcebe3b4f7ab1c8e))
- Add --hide-column option for list dialogs - ([b6cfa2f](https://github.com/QaidVoid/zenity-rs/commit/b6cfa2f8d23199f7be484d1adcd0df9e3c1934d3))
- Improve message dialog text handling - ([90d7296](https://github.com/QaidVoid/zenity-rs/commit/90d72965c79b56ae2422df05dd97ca1b2249b630))

## [0.1.1](https://github.com/QaidVoid/zenity-rs/compare/v0.1.0...v0.1.1) - 2026-01-19

### Other

- Reorganize help to show options per dialog type - ([1b40ea9](https://github.com/QaidVoid/zenity-rs/commit/1b40ea9f43d71a448b68a2db1ecd9c2a3aa838e3))
- Add text cursor to entry dialog input field - ([8208ebc](https://github.com/QaidVoid/zenity-rs/commit/8208ebc796c02e789472cce3838c34e79c10ca9d))
- Add cursor shape support for text input fields - ([0a92d73](https://github.com/QaidVoid/zenity-rs/commit/0a92d7368c206b6f177275564d61875d2c3bebb1))
- Add forms dialog to README - ([9044129](https://github.com/QaidVoid/zenity-rs/commit/9044129da0ba00ea48a785bb4d1ad85c5aa08c5c))
- Add forms dialog for multiple input fields - ([dd28d45](https://github.com/QaidVoid/zenity-rs/commit/dd28d451e782dba186346657caa50a51b80bb42e))
- Update README with text-info and scale dialogs - ([4649955](https://github.com/QaidVoid/zenity-rs/commit/464995576f297a212a159abae52b4729df728f63))
- Add --scale dialog for selecting numeric values with a slider - ([e33341d](https://github.com/QaidVoid/zenity-rs/commit/e33341d4c7fb955b44c5f0152fe0ef5858e9504d))
- Add --text-info dialog for displaying scrollable text - ([c6b1705](https://github.com/QaidVoid/zenity-rs/commit/c6b17057602469e0c4dab668532fe591e103d1a8))
- Add --width and --height CLI flags for custom dialog dimensions - ([89f9497](https://github.com/QaidVoid/zenity-rs/commit/89f94979653d6702ab20364f41d70d867bd036cf))
- Fix Wayland poll_for_event not reading events from socket - ([5f9f4d8](https://github.com/QaidVoid/zenity-rs/commit/5f9f4d8c1601ddb3f763d62a5faf34d858384bcf))

## [0.1.0] - 2026-01-18

### Other

- Add release workflows for automated releases - ([c4d8c55](https://github.com/QaidVoid/zenity-rs/commit/c4d8c5568af0196c11f56af5ec6e50f87dfa69c7))
- Add HiDPI scaling support for crisp text rendering - ([f0663c4](https://github.com/QaidVoid/zenity-rs/commit/f0663c45e59e8ebe82330caede5c6085ffee84c8))
- Improve calendar dialog with month/year dropdowns - ([948e5a1](https://github.com/QaidVoid/zenity-rs/commit/948e5a18932f3ca931ea1a403adf50f34d72b401))
- Set rust-toolchain to nightly - ([060640a](https://github.com/QaidVoid/zenity-rs/commit/060640a32a249a86863876be97d4c8b55932dcf3))
- Add README - ([8f068ed](https://github.com/QaidVoid/zenity-rs/commit/8f068ed18ce7c96adec4a15b02a7d852c840c740))
- Fix keyboard layout handling - ([60bc2d6](https://github.com/QaidVoid/zenity-rs/commit/60bc2d6377ec21233cd7e4d31cb0911279883067))
- Fix unused assignment warnings in list dialog - ([96dc38b](https://github.com/QaidVoid/zenity-rs/commit/96dc38b5e43a707e000c044fd3e4de516ecc8728))
- Show help when run without arguments - ([16107c1](https://github.com/QaidVoid/zenity-rs/commit/16107c189664eb6ea23c1339ee5c221417a111a4))
- Rename to zenity-rs, add timeout support, cleanup - ([f64043d](https://github.com/QaidVoid/zenity-rs/commit/f64043d1bbafb593e180b3583ff6b35851ae9133))
- Add list selection and calendar dialogs - ([fd9a84f](https://github.com/QaidVoid/zenity-rs/commit/fd9a84fb0928a0e2a6716fafb678b56031b528b6))
- Enhance file selection dialog with modern UI - ([65a6d42](https://github.com/QaidVoid/zenity-rs/commit/65a6d42b9d90763378a53ed095550a9fd7dafc5d))
- Add progress and file selection dialogs - ([1d0f106](https://github.com/QaidVoid/zenity-rs/commit/1d0f1069c263b2754f0d4b1d863c6a0e79f86d4a))
- Add entry and password dialogs - ([3feea3a](https://github.com/QaidVoid/zenity-rs/commit/3feea3a41cebe7d3e4f8ed6dba08b6b2bfc79b75))
- Initial implementation of rask - ([784e67f](https://github.com/QaidVoid/zenity-rs/commit/784e67fc371e5f84f28157b180b965335725d329))
- Initial commit - ([ff0b14a](https://github.com/QaidVoid/zenity-rs/commit/ff0b14a02069fa7a96950ae87d9c8f8443d988f7))
