# Unreleased

## `ipmi-rs`
* Add `Rmcp::deactivate` to close the active IPMI session, and close the previous session when re-activating. It reports failures as a dedicated `DeactivationError`.

## `ipmi-rs-core`
* Add `CloseSession`, and report an invalid session ID (`0x87`) as a typed error.
* Add `SetSessionPrivilegeLevel` so callers can raise the session privilege after activation; Administrator-only commands otherwise fail with `insufficient privilege level`. Its command-specific completion codes (`0x80`-`0x82`) are reported as typed errors.
* BREAKING: Add `no_std` support and allocation-free command encoding through a new `EncodeIpmiCommand` supertrait.
* BREAKING: `SetLanConfigParameters` is now generic over its parameter data (`T: AsRef<[u8]>`, default `&'static [u8]`). Use `to_owned` to get a `SetLanConfigParameters<Vec<u8>>`.
* BREAKING: `LanConfigParameterRequest` and `LanConfigParameterData` borrow their `Raw` payload (`&[u8]`) and are available without `alloc`. `LanConfigParameter::parse` no longer requires `alloc`; add `LanConfigParameterRequest::encode` to serialize into a caller-provided buffer.
* Add allocation-free `Unit::with_value`/`UnitValue`, `Unit::display_str` and `Value::as_display`, and export `storage::sdr::IsPlural`.

# [0.5.0](https://github.com/datdenkikniet/ipmi-rs/tree/v0.5.0)

* BREAKING: Refactor `IpmiCommand` to reduce/remove completion-code validation for ipmlementors. ([#28])
* BREAKING: Remove `IpmiCommandError`. ([#28])
* BREAKING: Remove `Success` variant from and rename `CompletionCode` to `CompletionErrorCode`. ([#28])
* BREAKING: Split into multiple crates & rename some structs. ([#33])

## `ipmi-rs-core`
* BREAKING: Support Generic Device Locator Record. ([#36])
* Add support for `ReserveSel` and `ClearSel` commands. (#[37])

## `ipmi-rs`
* file: use `poll` instead of busy-wait. ([#40])
* rmcp: correctly en/decode ASF IANA fields. ([#41])
* BREAKING: rmcp: fix panics for specific RMCP+ payloads. ([#42], [#44])

[#28]: https://github.com/datdenkikniet/ipmi-rs/pull/28
[#33]: https://github.com/datdenkikniet/ipmi-rs/pull/33
[#36]: https://github.com/datdenkikniet/ipmi-rs/pull/36
[#37]: https://github.com/datdenkikniet/ipmi-rs/pull/37
[#40]: https://github.com/datdenkikniet/ipmi-rs/pull/40
[#41]: https://github.com/datdenkikniet/ipmi-rs/pull/41
[#42]: https://github.com/datdenkikniet/ipmi-rs/pull/42
[#44]: https://github.com/datdenkikniet/ipmi-rs/pull/44

# [0.4.0](https://github.com/datdenkikniet/ipmi-rs/tree/v0.4.0)

* Handle invalid `OwnerKey` while parsing `SensorKey`. ([#25])

[#25]: https://github.com/datdenkikniet/ipmi-rs/pull/25

# [0.3.1](https://github.com/datdenkikniet/ipmi-rs/tree/v0.3.1)

* Fix: Continue iteration after recoverable errors in SdrIter. ([#23])

[#23]: https://github.com/datdenkikniet/ipmi-rs/pull/23

# [0.3.0](https://github.com/datdenkikniet/ipmi-rs/tree/v0.3.0)

* Support for sending bridged IPMB messages for sensors that are not available on the system
  interface for File-based connections. `GetSensorReading::new()` and `GetSensorReading::for_sensor()`
  have been replaced with`GetSensorReading::for_sensor_key()` which now takes a `&Sensorkey`. ([#6])
* Fix parsing ID String modifier in `CompactSensorRecord` ([#7])
* Validate sequence numbers for `File` connections. ([#11])
* Breaking change: rename `Loggable::into_log` to `Loggable::as_log` as part of clippy cleanup. ([#12])
* Breaking change: use newtype & typesafe variants for `Channel` and `ChannelNumber` in relevant places. ([#14])
* Breaking change: remove duplicate `get_channel_authentication_capabilities` file. ([#14])
* Rudimentary RMCP+ support. ([#13])
* Add more SDR record types. ([#10], [#18])
* Breaking change: improve error reporting in SDR records. ([#10], [#18])
* Fix SDR iteration. ([#19])

[#6]: https://github.com/datdenkikniet/ipmi-rs/pull/6
[#7]: https://github.com/datdenkikniet/ipmi-rs/pull/7
[#10]: https://github.com/datdenkikniet/ipmi-rs/pull/10
[#11]: https://github.com/datdenkikniet/ipmi-rs/pull/11
[#12]: https://github.com/datdenkikniet/ipmi-rs/pull/12
[#13]: https://github.com/datdenkikniet/ipmi-rs/pull/13
[#14]: https://github.com/datdenkikniet/ipmi-rs/pull/14
[#18]: https://github.com/datdenkikniet/ipmi-rs/pull/18
[#19]: https://github.com/datdenkikniet/ipmi-rs/pull/19

# [0.2.1](https://github.com/datdenkikniet/ipmi-rs/tree/v0.2.1)

* Use correct bit for detecting signedness of full-record sensor scaling field `B`. ([#4])

[#4]: https://github.com/datdenkikniet/ipmi-rs/pull/4

# [0.2.0](https://github.com/datdenkikniet/ipmi-rs/tree/v0.2.0)

Initial release.
