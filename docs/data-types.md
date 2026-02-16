# Data Types (Rust)

Every value in Rust has a type, known at compile time (`statically typed`).

## Type annotations

Rust often infers types, but you sometimes must annotate:

```rust
let guess: u32 = "42".parse().expect("Not a number!");
```

Without `: u32`, `parse()` can be ambiguous.

## Scalar types

Scalar = single value.

### 1) Integers

- Signed: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`
- Unsigned: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- Default integer type: `i32`
- `isize`/`usize`: pointer-sized (depends on 32-bit vs 64-bit architecture)

Common integer literals:

- Decimal: `98_222`
- Hex: `0xff`
- Octal: `0o77`
- Binary: `0b1111_0000`
- Byte (`u8`): `b'A'`

Overflow behavior:

- Debug build: panic on overflow
- Release build: wraps (two's complement)
- Safer methods: `checked_*`, `wrapping_*`, `overflowing_*`, `saturating_*`

### 2) Floating-point

- Types: `f32`, `f64`
- Default: `f64`
- IEEE-754 representation

### 3) Boolean

- Type: `bool`
- Values: `true`, `false`

### 4) Character

- Type: `char`
- 4 bytes, Unicode scalar value
- Example: `'z'`, `'ℤ'`, `'😻'`

## Compound types

Compound = multiple values grouped together.

### 1) Tuple

- Fixed length
- Can mix types

```rust
let tup: (i32, f64, u8) = (500, 6.4, 1);
let (x, y, z) = tup; // destructuring
let first = tup.0;   // index access
```

- Unit type: `()` (empty tuple, “no value”)

### 2) Array

- Fixed length
- All elements must be same type
- Usually stack-allocated

```rust
let a = [1, 2, 3, 4, 5];
let a: [i32; 5] = [1, 2, 3, 4, 5];
let repeated = [3; 5]; // [3, 3, 3, 3, 3]
```

Access:

```rust
let first = a[0];
```

Out-of-bounds indexing causes a runtime panic.

## Quick rule of thumb

- Use `i32` for general integer math unless you need a specific range/size.
- Use `usize` for indexing.
- Use arrays when size is fixed and known.
- Use `Vec<T>` when size can change.
