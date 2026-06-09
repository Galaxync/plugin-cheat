# Offsets and Health Data

The runtime offset loader lives in `pubg/src/config.rs`. It provides built-in
defaults for the currently checked-in `offsets.txt` version and can load an
override JSON file from `VT_PUBG_OFFSETS_PATH`.

`client.rs` still contains `raw_struct` definitions because the types are useful
for pointer wrappers and compatibility with existing code. The main state path
reads PUBG fields through `StatePubgOffsets`, so the critical field offsets can
be changed by configuration without rebuilding.

## Health Fields

The `ACharacter` health fields keep names derived from the upstream offsets
file:

- `Health0`: guard flag used to decide whether the primary health path is valid.
- `Health1`: secondary guard value.
- `Health2`: fallback plain `f32` health value.
- `Health3`: byte offset added to the primary health location.
- `Health4`: primary health base offset.
- `Health5`: encrypted-health flag.
- `Health6`: offset into the 64-byte XOR key stream.

`StatePlayerInfo::get_health` is the readable interpretation. It reads these
fields through runtime offsets, validates finite `f32` output, and applies the
XOR stream only when `Health5` indicates encrypted health.

## Xenuine Decrypt Function

`StateDecrypt` reads the configured `XenuineDecrypt` entry, copies the target
function bytes into executable memory, patches the function prologue expected by
the local call path, and exposes `decrypt` for encrypted pointers.

On Windows the copied function pointer uses `extern "system"` so the code uses
the supported Windows x64 calling convention instead of the deprecated
`fastcall` ABI spelling.
