# Dragon Pet (Rust)

A tiny terminal pet game written for Rust beginners. Hatch a dragon, feed it,
play with it, and watch it grow from an egg into an elder dragon. It digs up
random treasure while playing, and it will run away if you neglect it!

## Run it

1. Install Rust from https://rustup.rs
2. In this folder run:

```
cargo run
```

No external crates are used, so it builds in seconds.

## Controls

| Key | Action |
|-----|--------|
| f | Feed |
| p | Play (may find treasure) |
| s | Sleep |
| t | Sing |
| h | View the treasure hoard |
| q | Quit |

## What you can learn from the code (src/main.rs)

- `struct` and `impl`: the `Dragon` holds its stats and has methods like `feed`.
- `enum` and `match`: `Stage` models the life cycle; `match` picks art and text.
- `Vec<String>`: the treasure hoard.
- A hand-written random number generator (`Rng`), so no crates needed.
- Reading keyboard input with `std::io`.

## Ideas to extend it

- Save and load the dragon to a file.
- Add a new action, such as "bathe" or "go on an adventure".
- Add a second pet type by making a `Pet` trait.
- Give the dragon a random personality that changes its stats.
