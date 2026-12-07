// A while loop that keep creating gamehouse.
// Inside that thread we will wait for child thread to to host the game and keep the connection alive.
// We will list the open threads with send receive.
// we will connect two thread.
// Two threads host and client.
//      The difference of host is we take it as a note for sending data.
//      Two thread function upon request.
//
/*
* There are few thins we should consider how it works and how to plain it:
* How does commmunication works between threads:
* -    Problem How does sender and receiver works?
* -    can we limit which thrad to send it?
*
* Main thread should be always running and answering the questions.
* We can use mutex of that comm between thread.
* But in any case we should be able todistinguish many different games right? anyway let's ignore that part than.

*/
#![allow(unused_imports)]
use shared::{client, game, host}; // constant values for readiblity
use std::io::{Read, Write}; // to write over network
use std::{
    net::{TcpListener, TcpStream},
    sync::mpsc::{Receiver, Sender, channel},
    // sync::Barrier, // what was that for?
    thread,
}; // cleint: TcpStream server: TcpListener + TcpStream. (tcpstream creares tcplistner for server. as a result both of them com between them.)

fn handle_client(mut stream: TcpStream, rx: Receiver<i32>) {
    let addr = stream.peer_addr().unwrap();
    println!("Client connected: {}", addr);

    let _ = stream.write_all(b"Hi from the server! Send a message.\n");

    let mut buf = [0u8; 512];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => {
                // Client closed the connection cleanly
                println!("Client disconnected: {}", addr);
                break;
            }
            Ok(n) => {
                let msg = String::from_utf8_lossy(&buf[..n]);
                println!("[{}]: {}", addr, msg.trim());
                let _ = stream.write_all(b"Server received your message\n");
            }
            Err(e) => {
                eprintln!("Connection error with {}: {}", addr, e);
                break;
            }
        }
    }
}

fn main() {
    // tcp stream
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server listening on 127.0.0.1:8080");
    // accept multip clients
    // send mesg and print them in client

    // create channel for communication
    let (tx, rx) = channel::<i32>();

    // loop for thread
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || handle_client(stream, rx));
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
                continue;
            }
        };
    }

    // Ok(())
}
