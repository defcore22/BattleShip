use owo_colors::OwoColorize;
use shared::{game, ingame};
use std::env;
use std::io::{self, Read, Write};
use std::net::TcpStream;

const WATER: u8 = 0; // white
const GREEN: u8 = 1; // no hit yet
const RED: u8 = 2; // hit
const PLAIN: u8 = 3; // no color (before placement)

// fn // // clear_screen  () {
//     print!("\x1B[2J\x1B[1;1H");
//     io::stdout().flush().unwrap();
// }

fn read_byte(stream: &mut TcpStream) -> Option<u8> {
    let mut b = [0u8; 1];
    stream.read_exact(&mut b).ok()?;
    Some(b[0])
}

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn ask_number(msg: &str, min: usize, max: usize) -> u8 {
    loop {
        if let Ok(n) = prompt(msg).parse::<usize>() {
            if n >= min && n <= max {
                return n as u8;
            }
        }
        println!("Please enter a number between {} and {}.", min, max);
    }
}

/// "A12" -> (1, 2)
fn parse_point(tok: &str, rows: usize, cols: usize) -> Option<(usize, usize)> {
    let b = tok.as_bytes();
    if b.len() != 3 || (b[0] != b'A' && b[0] != b'a') {
        return None;
    }
    if !b[1].is_ascii_digit() || !b[2].is_ascii_digit() {
        return None;
    }
    let r = (b[1] - b'0') as usize;
    let c = (b[2] - b'0') as usize;
    if r < rows && c < cols {
        Some((r, c))
    } else {
        None
    }
}

fn print_cell(label: &str, state: u8) {
    match state {
        GREEN => print!("{} ", label.green()),
        RED => print!("{} ", label.red()),
        WATER => print!("{} ", label.white()),
        _ => print!("{} ", label),
    }
}

/// Own grid and enemy grid next to each other.
/// own: 0 empty, 1 ship, 2 hit ship (same as color codes).
/// enemy: GREEN not shot yet, WATER miss, RED hit.
fn print_grids(rows: usize, cols: usize, own: &[u8], enemy: &[u8]) {
    // clear_screen ();
    println!();
    println!(
        "{:<width$}    {}",
        "== MY FLEET ==",
        "== ENEMY WATERS ==",
        width = cols * 4
    );
    for r in 0..rows {
        for c in 0..cols {
            print_cell(&format!("A{}{}", r, c), own[r * cols + c]);
        }
        print!("   ");
        for c in 0..cols {
            print_cell(&format!("A{}{}", r, c), enemy[r * cols + c]);
        }
        println!();
    }
    println!();
}

fn print_plain(rows: usize, cols: usize) {
    // clear_screen ();
    println!();
    for r in 0..rows {
        for c in 0..cols {
            print_cell(&format!("A{}{}", r, c), PLAIN);
        }
        println!();
    }
    println!();
}

fn place_ships(rows: usize, cols: usize, ships: usize) -> Vec<u8> {
    let mut board = vec![0u8; rows * cols];
    let mut placed = 0;

    print_plain(rows, cols);
    while placed < ships {
        let line = prompt(&format!(
            "Place your ships, separated by spaces (e.g. A00 A12). Need {} more: ",
            ships - placed
        ));
        for tok in line.split_whitespace() {
            if placed == ships {
                break; // ignore the excessive ones
            }
            match parse_point(tok, rows, cols) {
                Some((r, c)) => {
                    let idx = r * cols + c;
                    if board[idx] == 0 {
                        board[idx] = 1;
                        placed += 1;
                    } else {
                        println!("{} already has a ship, skipped.", tok);
                    }
                }
                None => println!("'{}' is not a valid point, skipped.", tok),
            }
        }
    }
    board
}

fn main() {
    let addr = env::args().nth(1).expect("Usage: program <IP:PORT>");
    let mut stream = TcpStream::connect(&addr).expect("We couldn't connect to the server.");

    println!("Connected. Waiting for an opponent...");
    let role = match read_byte(&mut stream) {
        Some(r) => r,
        None => {
            println!("Server closed the connection.");
            return;
        }
    };
    let is_host = role == game::HOST;

    // ---- game info ----
    let (rows, cols, ships) = if is_host {
        println!("You are the HOST. Set up the game.");
        let rows = ask_number("Rows (1-9): ", 1, 9) as usize;
        let cols = ask_number("Columns (1-9): ", 1, 9) as usize;
        let ships = ask_number("Number of ships: ", 1, rows * cols) as usize;
        stream
            .write_all(&[rows as u8, cols as u8, ships as u8])
            .unwrap();
        (rows, cols, ships)
    } else {
        println!("You JOINED a game. Waiting for the host's game info...");
        let mut info = [0u8; 3];
        if stream.read_exact(&mut info).is_err() {
            println!("Opponent left before the game started.");
            return;
        }
        println!("Grid {}x{}, {} ships.", info[0], info[1], info[2]);
        (info[0] as usize, info[1] as usize, info[2] as usize)
    };

    // ---- placement ----
    let mut own = place_ships(rows, cols, ships);
    let mut enemy = vec![GREEN; rows * cols];
    let mut hits_taken = 0usize;
    print_grids(rows, cols, &own, &enemy);

    // ---- game loop (host shoots first) ----
    let mut my_turn = is_host;
    loop {
        if my_turn {
            // pick a point
            let (r, c) = loop {
                let line = prompt("Your turn! Point to shoot (e.g. A23): ");
                match parse_point(&line, rows, cols) {
                    Some((r, c)) if enemy[r * cols + c] == GREEN => break (r, c),
                    Some(_) => println!("You already shot there."),
                    None => println!("Invalid point."),
                }
            };
            stream.write_all(&[r as u8, c as u8]).unwrap();
            println!("Waiting for the result...");

            match read_byte(&mut stream) {
                Some(ingame::HIT) => {
                    enemy[r * cols + c] = RED;
                    println!("{}", "HIT!".red());
                }
                Some(ingame::MISS) => {
                    enemy[r * cols + c] = WATER;
                    println!("{}", "MISS!".white());
                }
                Some(ingame::WIN) => {
                    enemy[r * cols + c] = RED;
                    print_grids(rows, cols, &own, &enemy);
                    println!("{}", "YOU WIN!".green());
                    break;
                }
                _ => {
                    println!("Connection lost.");
                    break;
                }
            }
        } else {
            println!("Waiting for the other side to play...");
            let first = match read_byte(&mut stream) {
                Some(b) => b,
                None => {
                    println!("Connection lost.");
                    break;
                }
            };
            if first == ingame::WIN {
                // server tells us the opponent left
                println!("{}", "Opponent left. YOU WIN!".green());
                break;
            }
            let second = match read_byte(&mut stream) {
                Some(b) => b,
                None => {
                    println!("Connection lost.");
                    break;
                }
            };
            let (r, c) = (first as usize, second as usize);
            if r >= rows || c >= cols {
                println!("Opponent sent an invalid shot.");
                break;
            }
            let idx = r * cols + c;
            println!("Opponent shot A{}{}", r, c);

            if own[idx] == 1 {
                own[idx] = RED;
                hits_taken += 1;
                if hits_taken == ships {
                    let _ = stream.write_all(&[ingame::WIN]);
                    print_grids(rows, cols, &own, &enemy);
                    println!("{}", "YOU LOST! All your ships are sunk.".red());
                    break; // closing the connection
                }
                let _ = stream.write_all(&[ingame::HIT]);
                println!("{}", "They HIT you!".red());
            } else {
                let _ = stream.write_all(&[ingame::MISS]);
                println!("{}", "They MISSED!".white());
            }
        }

        print_grids(rows, cols, &own, &enemy);
        my_turn = !my_turn;
    }
    // stream is dropped here, so the connection closes
}
