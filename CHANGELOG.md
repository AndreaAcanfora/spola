# Changelog

## Unreleased

- `sort` raises an error on mixed types and NaN; on some lists it crashed the process.
- `range` no longer runs out of memory near the limits of 64-bit integers.
- Ints and floats compare exactly, also above 2^53.
- `parse_json` rejects unpaired surrogates in `\u` escapes instead of decoding them to a wrong character.
- Checkpoints whose names differ only in the extension no longer share a temporary file.
- `await sleep(x)` fails when `x` is not a number, instead of not sleeping.

## 0.1.0 (2026-11-09)

First release.

- The language: integers, floats, strings with interpolation, lists, ordered maps, closures, recursion, `for`/`while`,
  optional semicolons, 34 built-in functions.
- Bytecode compiler and stack VM with a mark-and-sweep garbage collector.
- Effects with `await`, and checkpoints of the whole VM state that resume byte for byte, validated on load.
- The `spola` command: `run --state` (file or Redis-compatible server), `resume --with`, `inspect`, `disasm`,
  `check`; effects `sleep`, `ask`, `now`, `random`, `env`, `exec`, `read_file`, `write_file`.
- The playground: WebAssembly VM, kill and restore, checkpoints that survive a page reload, time travel.
