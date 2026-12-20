# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/foldhash-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Nothing is proved about collisions, and the hash is not cryptographic. With a seed that is fixed or known, keys that
  collide can be worked out. A key that is equal to the hasher's own seed has the hash 0.
- This port has no source of random numbers, so no state here seeds itself. A seed protects only if the caller brings
  one that others can't guess.
- The proofs say nothing about time, memory use or timing attacks.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `foldhash` (looked up on 2026-12-20).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
