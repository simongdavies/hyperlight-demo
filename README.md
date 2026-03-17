# Hyperlight Demo

The simplest possible [Hyperlight](https://github.com/hyperlight-dev/hyperlight) demo — a host that spins up a micro-VM, a guest inside the VM that calls back to the host to add two numbers, and then prints the result.

## Diagram

```
┌──────────────────────────────────┐
│  Host Process                    │
│                                  │
│  1. Creates micro-VM sandbox     │
│  2. Registers HostAdd(a, b)      │
│  3. Calls guest Add(2, 3)        │
│                                  │
│  ┌────────────────────────────┐  │
│  │  Guest (micro-VM)          │  │
│  │                            │  │
│  │  Add(a, b):                │  │
│  │    result = HostAdd(a, b)  │  │
│  │    HostPrint(result)       │  │
│  │    return result           │  │
│  └────────────────────────────┘  │
│                                  │
│  4. Receives result: 5           │
└──────────────────────────────────┘
```

## Prerequisites

1. **Linux with KVM/mshv/WHP support or WSL2 with kvm enabled** — needed to run micro-VMs (see [Hyperlight docs](https://github.com/hyperlight-dev/hyperlight#try-it-yourself))
2. **Rust 1.89+** — `rustup update`
3. **just** — `cargo install just`
4. **cargo-hyperlight** — `cargo install --locked cargo-hyperlight`
5. **clang / LLVM** — needed to build guests (see [Hyperlight docs](https://github.com/hyperlight-dev/hyperlight#try-it-yourself))

## Build & Run

From the project root:

```sh
just run
```

Or step by step:

```sh
# 1. Build the guest (produces a bare-metal binary for the micro-VM)
just build-guest

# 2. Build and run the host
just run
```

## Expected Output

```
2 + 3 = 5
Host received result: 5
```

## Demo Video

![Hyperlight Demo](demo.gif)

## Project Structure

```
hyperlight-demo/
├── Justfile              # Build recipes
├── guest/
│   ├── Cargo.toml        # no_std guest crate (built with cargo hyperlight)
│   └── src/main.rs       # Guest: exposes Add(), calls HostAdd()
└── host/
    ├── Cargo.toml         # Host binary crate
    └── src/main.rs        # Host: registers HostAdd(), calls guest Add()
```

## How It Works

1. The **host** creates a micro-VM sandbox, loads the guest binary, and registers a `HostAdd(a, b) -> i32` function
2. The host calls the guest's `Add(2, 3)` function
3. The **guest** (running inside the VM) calls back to `HostAdd(2, 3)` on the host to get the sum
4. The guest prints `2 + 3 = 5` via the default `HostPrint` host function
5. The guest returns the result to the host
6. The host prints the received result
