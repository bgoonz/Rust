# Ownership (Rust)

Ownership is Rust's memory model. It manages memory at compile time without a garbage collector.

## Why it exists

Ownership solves three core problems safely:

- Tracking who can use heap data
- Preventing duplicate frees and dangling pointers
- Freeing memory exactly once at the right time

## Stack vs Heap (mental model)

- `Stack`: fixed-size data, very fast push/pop, compile-time known size.
- `Heap`: dynamic-size data, allocated at runtime, accessed through a pointer.
- Ownership mostly matters when heap-backed values are involved (like `String`).

## Three ownership rules

1. Each value has one owner.
2. Only one owner exists at a time.
3. When the owner goes out of scope, the value is dropped.

## Scope and `drop`

When a variable leaves scope, Rust automatically calls `drop` for owned values.
For heap-backed types, `drop` releases heap memory.

## Move semantics

For non-`Copy` types (like `String`), assignment moves ownership:

```rust
let s1 = String::from("hello");
let s2 = s1; // move
// s1 is no longer valid
```

Rust invalidates the old binding to prevent double free.

## `clone` for deep copies

Use `clone()` when you intentionally want a new heap allocation:

```rust
let s1 = String::from("hello");
let s2 = s1.clone(); // deep copy
```

`clone()` can be expensive; use it deliberately.

## `Copy` types

Simple stack-only types (like `i32`, `bool`, `char`, and tuples of `Copy` types) are copied on assignment:

```rust
let x = 5;
let y = x; // copy, both usable
```

Types that implement `Drop` cannot implement `Copy`.

## Ownership in functions

Passing arguments follows the same rules as assignment:

- `String` usually moves into a function.
- `i32` and other `Copy` types are copied.
- Returning a value moves ownership back to the caller.

## Practical takeaway

- Default assumption: assignment/passing for heap-backed data moves ownership.
- Use `clone()` when you truly need two owned copies.
- Next feature to learn for ergonomic reuse: references (`&T`, `&mut T`).

