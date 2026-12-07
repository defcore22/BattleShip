#![allow(unused_imports)]

use shared::{client, game, host}; // constants for readiblity
use std::env;
use std::io::{Read, Write}; // to write over network
use std::net::TcpStream; // which establishes the connection. No need listening. // constant values for readiblity // command line arg

fn main() {
    let addr = env::args().nth(1).expect("Usage: program <IP:PORT>");
    let mut buff = [0u8; 1024];

    let mut stream = TcpStream::connect(&addr[1]).expect("We couldn't connect to the server.");
    let bytes_read = stream.read(&mut buff).unwrap();
    println!("messg from server is: {bytes_read}");
}

// Think it TCPstream as a guest and TCPlistener as a host of the meeting. They both will have friendly attitude but you go to home of host you know.
