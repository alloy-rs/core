# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.8.0](https://github.com/alloy-rs/core/releases/tag/v1.8.0) - 2026-12-15

### Bug Fixes

- [sol-macro] Reject ambiguous event interface decoding ([#1191](https://github.com/alloy-rs/core/issues/1191))

### Dependencies

- [sol-macro] Hash signatures with tiny-keccak ([#1233](https://github.com/alloy-rs/core/issues/1233))

### Features

- [sol-macro] Emit internalType in #[sol(abi)] ABIs ([#1244](https://github.com/alloy-rs/core/issues/1244))

### Miscellaneous Tasks

- Release 1.8.0

### Performance

- [sol-macro] Override abi_encode on generated call and error enums ([#1245](https://github.com/alloy-rs/core/issues/1245))
- [sol-macro] Compute EIP-712 encodeType and typeHash at expansion time ([#1240](https://github.com/alloy-rs/core/issues/1240))
- [sol-macro] Avoid cloning structs in size and packed encoding ([#1235](https://github.com/alloy-rs/core/issues/1235))
- [sol-macro] Drop generated trait methods that match the defaults ([#1232](https://github.com/alloy-rs/core/issues/1232))
- [sol-macro] Inline generated IntoLogData methods ([#1227](https://github.com/alloy-rs/core/issues/1227))
- [sol-macro] Emit compact static data for #[sol(abi)] ([#1223](https://github.com/alloy-rs/core/issues/1223))

## [1.7.3](https://github.com/alloy-rs/core/releases/tag/v1.7.3) - 2026-09-10

### Miscellaneous Tasks

- Release 1.7.3

## [1.7.2](https://github.com/alloy-rs/core/releases/tag/v1.7.2) - 2026-09-03

### Features

- [sol-types] Add strict ABI decoding ([#1180](https://github.com/alloy-rs/core/issues/1180))

### Miscellaneous Tasks

- Release 1.7.2

## [1.7.1](https://github.com/alloy-rs/core/releases/tag/v1.7.1) - 2026-08-25

### Miscellaneous Tasks

- Release 1.7.1

## [1.7.0](https://github.com/alloy-rs/core/releases/tag/v1.7.0) - 2026-08-25

### Bug Fixes

- [sol-macro] Preserve nested ABI component names ([#1162](https://github.com/alloy-rs/core/issues/1162))
- Restore changelogs ([#1154](https://github.com/alloy-rs/core/issues/1154))

### Features

- [sol-types] Add AbiDecoderConfig ([#1167](https://github.com/alloy-rs/core/issues/1167))

### Miscellaneous Tasks

- Release 1.7.0

## [1.6.1](https://github.com/alloy-rs/core/releases/tag/v1.6.1) - 2026-07-16

### Bug Fixes

- [sol-macro] Derive namespaced custom types ([#1152](https://github.com/alloy-rs/core/issues/1152))
- [sol-macro] Fix UDT NAME constant generation stringify typo ([#1145](https://github.com/alloy-rs/core/issues/1145))
- [sol-macro] Derive Default for dynamic arrays of non-Default elements ([#1129](https://github.com/alloy-rs/core/issues/1129))
- [sol-macro] Derive builtin traits on overloaded event/error enums ([#1118](https://github.com/alloy-rs/core/issues/1118))
- [sol-macro-expander] Propagate extra_derives to the functions enum ([#1124](https://github.com/alloy-rs/core/issues/1124))
- Switch to proc-macro-error3 ([#1121](https://github.com/alloy-rs/core/issues/1121))

### Miscellaneous Tasks

- Release 1.6.1

## [1.6.0](https://github.com/alloy-rs/core/releases/tag/v1.6.0) - 2026-05-14

### Features

- [sol-macro] Helper builders for errors and events ([#1080](https://github.com/alloy-rs/core/issues/1080))

### Miscellaneous Tasks

- Release 1.6.0

## [1.5.7](https://github.com/alloy-rs/core/releases/tag/v1.5.7) - 2026-02-27

### Bug Fixes

- [sol-macro] Prevent direct String usage in expanded code ([#1076](https://github.com/alloy-rs/core/issues/1076))

### Miscellaneous Tasks

- Release 1.5.7 ([#1077](https://github.com/alloy-rs/core/issues/1077))

## [1.5.6](https://github.com/alloy-rs/core/releases/tag/v1.5.6) - 2026-02-12

### Miscellaneous Tasks

- Release 1.5.6
- Fix changelog

## [1.5.5](https://github.com/alloy-rs/core/releases/tag/v1.5.5) - 2026-02-11

### Miscellaneous Tasks

- Release 1.5.5

## [1.5.4](https://github.com/alloy-rs/core/releases/tag/v1.5.4) - 2026-01-28

### Miscellaneous Tasks

- Release 1.5.4
- [sol-macro] Use sha3 ([#1064](https://github.com/alloy-rs/core/issues/1064))

## [1.5.3](https://github.com/alloy-rs/core/releases/tag/v1.5.3) - 2026-01-27

### Miscellaneous Tasks

- Release 1.5.3

## [1.5.2](https://github.com/alloy-rs/core/releases/tag/v1.5.2) - 2025-12-22

### Miscellaneous Tasks

- Release 1.5.2

## [1.5.1](https://github.com/alloy-rs/core/releases/tag/v1.5.1) - 2025-12-18

### Miscellaneous Tasks

- Release 1.5.1

## [1.5.0](https://github.com/alloy-rs/core/releases/tag/v1.5.0) - 2025-12-16

### Miscellaneous Tasks

- Release 1.5.0

## [1.4.1](https://github.com/alloy-rs/core/releases/tag/v1.4.1) - 2025-10-14

### Miscellaneous Tasks

- Release 1.4.1
- Remove feature(doc_auto_cfg) ([#1019](https://github.com/alloy-rs/core/issues/1019))

## [1.4.0](https://github.com/alloy-rs/core/releases/tag/v1.4.0) - 2025-09-26

### Bug Fixes

- [sol-macro-expander] Propagate `all_derives` and `extra_derives` to periphery SC structs ([#1011](https://github.com/alloy-rs/core/issues/1011))
- [sol-macro] Remove #[automatically_derived] from non-trait impls ([#1012](https://github.com/alloy-rs/core/issues/1012))

### Features

- [sol-macro] Inherit attributes from contract ([#1004](https://github.com/alloy-rs/core/issues/1004))
- [sol-macro-expander] Add `Clone` trait to enum contracts containers ([#1003](https://github.com/alloy-rs/core/issues/1003))
- [sol-macro-expander] Add `name_by_selector` method for enum variant retrieval ([#995](https://github.com/alloy-rs/core/issues/995))

### Miscellaneous Tasks

- Release 1.4.0

### Performance

- [sol-macro] Improve abi expansion ([#1005](https://github.com/alloy-rs/core/issues/1005))

## [1.3.1](https://github.com/alloy-rs/core/releases/tag/v1.3.1) - 2025-08-17

### Bug Fixes

- [rpc] Check reserved function names ([#987](https://github.com/alloy-rs/core/issues/987))

### Miscellaneous Tasks

- Release 1.3.1

## [1.3.0](https://github.com/alloy-rs/core/releases/tag/v1.3.0) - 2025-07-22

### Miscellaneous Tasks

- Release 1.3.0
- Fix warning in generated code ([#976](https://github.com/alloy-rs/core/issues/976))

## [1.2.1](https://github.com/alloy-rs/core/releases/tag/v1.2.1) - 2025-06-20

### Miscellaneous Tasks

- Release 1.2.1

## [1.2.0](https://github.com/alloy-rs/core/releases/tag/v1.2.0) - 2025-06-04

### Dependencies

- Bump MSRV to 1.85 ([#959](https://github.com/alloy-rs/core/issues/959))

### Miscellaneous Tasks

- Release 1.2.0

## [1.1.3](https://github.com/alloy-rs/core/releases/tag/v1.1.3) - 2025-06-04

### Miscellaneous Tasks

- Release 1.1.3

## [1.1.2](https://github.com/alloy-rs/core/releases/tag/v1.1.2) - 2025-05-20

### Miscellaneous Tasks

- Release 1.1.2

## [1.1.1](https://github.com/alloy-rs/core/releases/tag/v1.1.1) - 2025-05-19

### Miscellaneous Tasks

- Release 1.1.1

## [1.1.0](https://github.com/alloy-rs/core/releases/tag/v1.1.0) - 2025-04-30

### Bug Fixes

- Array size evaluation with modulo operator ([#930](https://github.com/alloy-rs/core/issues/930))

### Features

- Add validated variants to ABI decoding methods ([#928](https://github.com/alloy-rs/core/issues/928))

### Miscellaneous Tasks

- Release 1.1.0

## [1.0.0](https://github.com/alloy-rs/core/releases/tag/v1.0.0) - 2025-04-03

### Bug Fixes

- [`sol-expander`] Rename from/into + impl From ([#905](https://github.com/alloy-rs/core/issues/905))
- [`sol!`] Pass correct call_struct to call_builder in expansion ([#901](https://github.com/alloy-rs/core/issues/901))
- [sol-macro] Rm fake transport from contract expansion ([#865](https://github.com/alloy-rs/core/issues/865))

### Features

- 1.0-rc.1
- [sol-macro] Improve call return encoding ([#909](https://github.com/alloy-rs/core/issues/909))
- [`sol!`] Gen unit/tuple structs for errors, calls, events with 0/1 param ([#883](https://github.com/alloy-rs/core/issues/883))
- [sol-macro] Function calls should directly yield result  ([#855](https://github.com/alloy-rs/core/issues/855))
- [sol-types] Rm `validate: bool`  ([#863](https://github.com/alloy-rs/core/issues/863))

### Miscellaneous Tasks

- Release 1.0.0
- Release 1.0.0-rc.1
- Release 0.8.25

### Other

- Merge branch 'main' into v1.0-rc

## [0.8.24](https://github.com/alloy-rs/core/releases/tag/v0.8.24) - 2025-03-21

### Features

- [sol-macro] Add `#![sol(extra_derives(...)]` ([#910](https://github.com/alloy-rs/core/issues/910))

### Miscellaneous Tasks

- Release 0.8.24

## [0.8.23](https://github.com/alloy-rs/core/releases/tag/v0.8.23) - 2025-03-13

### Miscellaneous Tasks

- Release 0.8.23

## [0.8.22](https://github.com/alloy-rs/core/releases/tag/v0.8.22) - 2025-02-27

### Miscellaneous Tasks

- Release 0.8.22

## [0.8.21](https://github.com/alloy-rs/core/releases/tag/v0.8.21) - 2025-02-10

### Bug Fixes

- [sol-macro] Call proc_macro_error handler manually ([#866](https://github.com/alloy-rs/core/issues/866))

### Features

- [`sol-macro-expander`] Increase resolve limit to 128 ([#864](https://github.com/alloy-rs/core/issues/864))

### Miscellaneous Tasks

- Release 0.8.21

## [0.8.20](https://github.com/alloy-rs/core/releases/tag/v0.8.20) - 2025-02-02

### Miscellaneous Tasks

- Release 0.8.20

## [0.8.19](https://github.com/alloy-rs/core/releases/tag/v0.8.19) - 2025-01-15

### Documentation

- Enable some useful rustdoc features on docs.rs ([#850](https://github.com/alloy-rs/core/issues/850))

### Miscellaneous Tasks

- Release 0.8.19

## [0.8.18](https://github.com/alloy-rs/core/releases/tag/v0.8.18) - 2025-01-04

### Miscellaneous Tasks

- Release 0.8.18

## [0.8.17](https://github.com/alloy-rs/core/releases/tag/v0.8.17) - 2025-01-04

### Features

- [sol-macro] Translate contract types to address ([#842](https://github.com/alloy-rs/core/issues/842))
- [sol-macro] Evaluate array sizes ([#840](https://github.com/alloy-rs/core/issues/840))

### Miscellaneous Tasks

- Release 0.8.17

### Testing

- [sol-macro] Add a test for missing_docs ([#845](https://github.com/alloy-rs/core/issues/845))

## [0.8.16](https://github.com/alloy-rs/core/releases/tag/v0.8.16) - 2025-01-01

### Miscellaneous Tasks

- Release 0.8.16

## [0.8.15](https://github.com/alloy-rs/core/releases/tag/v0.8.15) - 2024-12-09

### Miscellaneous Tasks

- Release 0.8.15

### Other

- Remove unsafe code from macro expansions ([#818](https://github.com/alloy-rs/core/issues/818))

## [0.8.14](https://github.com/alloy-rs/core/releases/tag/v0.8.14) - 2024-11-28

### Miscellaneous Tasks

- Release 0.8.14

## [0.8.13](https://github.com/alloy-rs/core/releases/tag/v0.8.13) - 2024-11-26

### Bug Fixes

- [sol-macro] Expand all getter return types ([#812](https://github.com/alloy-rs/core/issues/812))

### Dependencies

- Remove cron schedule for deps.yml ([#808](https://github.com/alloy-rs/core/issues/808))

### Miscellaneous Tasks

- Release 0.8.13 ([#813](https://github.com/alloy-rs/core/issues/813))
- Release 0.8.12 ([#806](https://github.com/alloy-rs/core/issues/806))
- Release 0.8.11 ([#803](https://github.com/alloy-rs/core/issues/803))

## [0.8.10](https://github.com/alloy-rs/core/releases/tag/v0.8.10) - 2024-10-28

### Miscellaneous Tasks

- Release 0.8.10

## [0.8.9](https://github.com/alloy-rs/core/releases/tag/v0.8.9) - 2024-10-21

### Miscellaneous Tasks

- Release 0.8.9

## [0.8.8](https://github.com/alloy-rs/core/releases/tag/v0.8.8) - 2024-10-14

### Bug Fixes

- [alloy-sol-macro] Allow clippy::pub_underscore_fields on `sol!` output ([#770](https://github.com/alloy-rs/core/issues/770))

### Miscellaneous Tasks

- Release 0.8.8

## [0.8.7](https://github.com/alloy-rs/core/releases/tag/v0.8.7) - 2024-10-08

### Miscellaneous Tasks

- Release 0.8.7

## [0.8.6](https://github.com/alloy-rs/core/releases/tag/v0.8.6) - 2024-10-06

### Bug Fixes

- Fix lint `alloy-sol-macro-expander` ([#760](https://github.com/alloy-rs/core/issues/760))

### Miscellaneous Tasks

- Release 0.8.6

## [0.8.5](https://github.com/alloy-rs/core/releases/tag/v0.8.5) - 2024-09-25

### Miscellaneous Tasks

- Release 0.8.5

## [0.8.4](https://github.com/alloy-rs/core/releases/tag/v0.8.4) - 2024-09-25

### Bug Fixes

- [sol-types] Check signature in SolEvent if non-anonymous ([#741](https://github.com/alloy-rs/core/issues/741))

### Miscellaneous Tasks

- Release 0.8.4

## [0.8.3](https://github.com/alloy-rs/core/releases/tag/v0.8.3) - 2024-09-10

### Bug Fixes

- [sol-macro] Correctly determine whether event parameters are hashes ([#735](https://github.com/alloy-rs/core/issues/735))
- [sol-macro] Namespaced custom type resolution ([#731](https://github.com/alloy-rs/core/issues/731))
- Parse selector hashes in `sol` macro ([#730](https://github.com/alloy-rs/core/issues/730))

### Miscellaneous Tasks

- Release 0.8.3

## [0.8.2](https://github.com/alloy-rs/core/releases/tag/v0.8.2) - 2024-09-06

### Miscellaneous Tasks

- Release 0.8.2

## [0.8.1](https://github.com/alloy-rs/core/releases/tag/v0.8.1) - 2024-09-06

### Dependencies

- Bump MSRV to 1.79 ([#712](https://github.com/alloy-rs/core/issues/712))

### Miscellaneous Tasks

- Release 0.8.1
- Use proc-macro-error2 ([#723](https://github.com/alloy-rs/core/issues/723))

## [0.8.0](https://github.com/alloy-rs/core/releases/tag/v0.8.0) - 2024-08-21

### Features

- [sol-macro] Support namespaces ([#694](https://github.com/alloy-rs/core/issues/694))

### Miscellaneous Tasks

- Release 0.8.0

### Other

- Implement specific bit types for integers ([#677](https://github.com/alloy-rs/core/issues/677))

## [0.7.7](https://github.com/alloy-rs/core/releases/tag/v0.7.7) - 2024-07-08

### Bug Fixes

- [sol-macro] Allow deriving `Default` on contracts ([#645](https://github.com/alloy-rs/core/issues/645))
- [sol-macro] Overridden event signatures ([#642](https://github.com/alloy-rs/core/issues/642))
- [sol-macro] Json feature ([#629](https://github.com/alloy-rs/core/issues/629))

### Documentation

- Add per-crate changelogs ([#669](https://github.com/alloy-rs/core/issues/669))
- Update some READMEs ([#641](https://github.com/alloy-rs/core/issues/641))

### Features

- IntoLogData ([#666](https://github.com/alloy-rs/core/issues/666))
- Add `abi_packed_encoded_size` ([#672](https://github.com/alloy-rs/core/issues/672))
- [sol-macro] Allow overridden custom errors ([#644](https://github.com/alloy-rs/core/issues/644))

### Miscellaneous Tasks

- Release 0.7.7
- Use workspace.lints ([#676](https://github.com/alloy-rs/core/issues/676))
- [sol-macro] Allow clippy all when emitting contract bytecode ([#674](https://github.com/alloy-rs/core/issues/674))

### Refactor

- Move `expand` from `sol-macro` to its own crate ([#626](https://github.com/alloy-rs/core/issues/626))

### Styling

- Sort derives ([#662](https://github.com/alloy-rs/core/issues/662))

[`dyn-abi`]: https://crates.io/crates/alloy-dyn-abi
[dyn-abi]: https://crates.io/crates/alloy-dyn-abi
[`json-abi`]: https://crates.io/crates/alloy-json-abi
[json-abi]: https://crates.io/crates/alloy-json-abi
[`primitives`]: https://crates.io/crates/alloy-primitives
[primitives]: https://crates.io/crates/alloy-primitives
[`sol-macro`]: https://crates.io/crates/alloy-sol-macro
[sol-macro]: https://crates.io/crates/alloy-sol-macro
[`sol-type-parser`]: https://crates.io/crates/alloy-sol-type-parser
[sol-type-parser]: https://crates.io/crates/alloy-sol-type-parser
[`sol-types`]: https://crates.io/crates/alloy-sol-types
[sol-types]: https://crates.io/crates/alloy-sol-types
[`syn-solidity`]: https://crates.io/crates/syn-solidity
[syn-solidity]: https://crates.io/crates/syn-solidity

<!-- generated by git-cliff -->
