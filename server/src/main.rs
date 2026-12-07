/******************************
 *
 * Server !!!
 *
 ******************************/
use shared::{game, ingame};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

/// One side of a game. Two threads per client:
///  - reader: reads from the client and pushes the bytes to the peer's channel.
///            When the client disconnects it sends WIN to the peer.
///  - writer: takes messages from our channel and writes them to the client.
fn spawn_side(stream: TcpStream, to_peer: Sender<Vec<u8>>, from_peer: Receiver<Vec<u8>>) {
    let mut writer = stream.try_clone().expect("clone failed");
    let mut reader = stream;

    thread::spawn(move || {
        for msg in from_peer {
            if writer.write_all(&msg).is_err() {
                break;
            }
        }
        // channel closed (peer's reader is done) -> cut the connection
        let _ = writer.shutdown(Shutdown::Both);
    });

    thread::spawn(move || {
        let mut buf = [0u8; 512];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => {
                    // client left = client lost, so the other one wins
                    let _ = to_peer.send(vec![ingame::WIN]);
                    break;
                }
                Ok(n) => {
                    if to_peer.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
        // to_peer is dropped here, which lets the peer's writer finish
    });
}

fn start_game(mut a: TcpStream, mut b: TcpStream) {
    println!("Pair ready: starting game");
    let _ = a.write_all(&[game::HOST]);
    let _ = b.write_all(&[game::JOIN]);

    let (tx_to_a, rx_a) = channel::<Vec<u8>>();
    let (tx_to_b, rx_b) = channel::<Vec<u8>>();

    // A's reader sends into B's channel and vice versa
    spawn_side(a, tx_to_b, rx_a);
    spawn_side(b, tx_to_a, rx_b);
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server listening on 127.0.0.1:8080");

    let mut waiting: Option<TcpStream> = None;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("Client connected: {}", stream.peer_addr().unwrap());
                match waiting.take() {
                    None => waiting = Some(stream), // first player waits
                    Some(first) => start_game(first, stream),
                }
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
                continue;
            }
        }
    }
}
