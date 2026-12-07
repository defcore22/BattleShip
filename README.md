# 🚢 Rust Battleship

A concurrent, networked **Battleship** game for the terminal, written in Rust.

Two clients connect to a central server, get matched with each other, place their fleets on a grid, and take turns firing torpedoes at coordinates. The first player to sink every enemy ship wins, and the server closes the connections.

```
== MY FLEET ==         == ENEMY WATERS ==
A00 A01 A02 A03        A00 A01 A02 A03
A10 A11 A12 A13        A10 A11 A12 A13
A20 A21 A22 A23        A20 A21 A22 A23
```

*(In the terminal the cells are colored: green, white and red. See [Grid colors](#grid-colors).)*

---

## Table of contents

- [Features](#features)
- [How it works](#how-it-works)
- [Project structure](#project-structure)
- [Getting started](#getting-started)
- [How to play](#how-to-play)
- [Protocol](#protocol)
- [Libraries used](#libraries-used)
- [Limitations](#limitations)

---

## Features

- Two-player Battleship over TCP
- Multi-threaded server that pairs clients and relays messages between them
- Host-configurable game: the host chooses the number of rows, columns and ships
- Colored side-by-side grids (your fleet and enemy waters)
- Screen is cleared before every grid redraw
- If a player disconnects, they lose and the opponent is automatically declared the winner

## How it works

The project is split into a **server**, a **client**, and a small **shared** crate holding the protocol constants.

```
 ┌────────────┐                ┌────────────┐                ┌────────────┐
 │  Client 1  │ ◄── TCP ─────► │   Server   │ ◄── TCP ─────► │  Client 2  │
 │   (host)   │                │ (messenger)│                │   (join)   │
 └────────────┘                └────────────┘                └────────────┘
```

### Server

The server is only a **messenger**. It does not know the rules of Battleship.

- Listens on `127.0.0.1:8080` and keeps running until it is forced to close.
- Pairs the first two clients that connect, and tells them their roles (`HOST` or `JOIN`).
- Each client gets a reader thread and a writer thread. Threads talk through `mpsc` channels: everything one client sends is forwarded to the other.
- If one client closes its connection, that client has lost, so the server sends the `WIN` flag to the other one.

### Client

All the game logic and interpretation live in the client.

**Before the game**

| Role | Behavior |
|------|----------|
| **Host** (sender) | Chooses rows, columns and number of ships, and sends them to the opponent |
| **Join** (receiver) | Waits for and receives the grid size and ship count from the host |

**In the game**

1. Each client creates a one-dimensional `Vec<u8>` of size `rows × columns`, initialized to `0`.
2. The grid is printed, every point labeled `A{row}{col}`.
3. The player enters ship positions separated by spaces (e.g. `A00 A12 A21`).
   - Fewer than the required number: the client asks for more.
   - More than the required number: the extra ones are ignored.
4. The grid is printed again with colors.
5. The host shoots first, then players alternate. After every turn the client prints `HIT`, `MISS`, `WIN` or `LOST` and redraws the grids. While waiting for the opponent it prints a "waiting" message.
6. When all of a player's ships are hit, they send `WIN` to the opponent and close the connection.

### Grid colors

| Color | Your fleet | Enemy waters |
|-------|-----------|--------------|
| 🟢 Green | Your ship, not hit yet | Not shot at yet |
| ⚪ White | Water (no ship) | Shot, but missed |
| 🔴 Red | Your ship that was hit | Enemy ship that you hit |

## Project structure

```
.
├── Cargo.toml          # workspace
├── client
│   ├── Cargo.toml
│   └── src/main.rs     # game client
├── server
│   ├── Cargo.toml
│   └── src/main.rs     # matchmaking + message relay
└── shared
    ├── Cargo.toml
    └── src/lib.rs      # protocol constants used by both sides
```

## Getting started

### Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable, 2021 edition or newer)
- A terminal with ANSI color support (Windows Terminal, macOS Terminal, most Linux terminals, the VS Code terminal)

### Build

```bash
git clone <your-repo-url>
cd <your-repo-folder>
cargo build --release
```

### Run

Open **three terminals** in the project folder.

**Terminal 1: server**
```bash
cargo run -p server
```

**Terminal 2 and 3: clients**
```bash
cargo run -p client -- 127.0.0.1:8080
```

The first client to connect becomes the **host**, the second one **joins**.

## How to play

1. **Host:** enter the number of rows (1-9), columns (1-9) and ships.
2. **Both players:** place your ships by typing coordinates separated by spaces:
   ```
   A00 A12 A21
   ```
   Coordinates are `A` followed by the row digit and the column digit.
3. **Take turns:** the host fires first. Enter one coordinate, for example `A23`.
4. Watch for `HIT!` or `MISS!` after each shot.
5. Sink all enemy ships to win. If your opponent leaves, you win automatically.

## Protocol

All messages are raw bytes relayed by the server. The constants live in `shared/src/lib.rs`.

| Constant | Value | Meaning |
|----------|-------|---------|
| `game::HOST` | 1 | Server → client: you are the host |
| `game::JOIN` | 2 | Server → client: you are joining |
| `game::LIST_GAME` | 3 | Reserved for future use |
| `ingame::HIT` | 1 | Shot result: hit |
| `ingame::MISS` | 2 | Shot result: miss |
| `ingame::NO_HIT` | 3 | Reserved |
| `ingame::WIN` | 100 | You won (all enemy ships sunk, or opponent left) |

**Message flow**

```
Server  → each client : [HOST] / [JOIN]
Host    → Joiner      : [rows, cols, ships]
Shooter → Defender    : [row, col]
Defender → Shooter    : [HIT] | [MISS] | [WIN]
Server  → remaining   : [WIN]   (when the other client disconnects)
```

Because the grid is limited to 9×9, the first byte of a shot is never `100`, so a client can always tell a shot apart from a `WIN` flag.

## Libraries used

**Both**
- `std::net::{TcpListener, TcpStream}` for networking
- `std::io::{Read, Write}` for reading and writing over TCP

**Server**
- `std::sync::mpsc::{Receiver, Sender, channel}` for communication between threads
- `std::thread` for threads

**Client**
- [`owo-colors`](https://crates.io/crates/owo-colors) for colored terminal output

## Limitations

- The server address is hard-coded to `127.0.0.1:8080` (change it in `server/src/main.rs` to play over a network).
- The server is designed for two players at a time.
- Grid size is limited to 9×9 so coordinates stay at one digit each.
- Ships are single cells (no multi-cell ships).

## Ideas for the future

- Multi-cell ships with orientation
- Lobby with `LIST_GAME` to choose which game to join
- Configurable server address and port
- Rematch option

---

Made with 🦀 Rust.
