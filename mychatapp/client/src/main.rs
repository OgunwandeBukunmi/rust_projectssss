use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::thread;
use rand::Rng;

fn main() {
    let stream = TcpStream::connect("127.0.0.1:7878").unwrap();

    println!("Connected to the chat server!");
    println!("Type a message and press Enter to send.");

    let read_stream = stream.try_clone().unwrap();

    thread::spawn(move || {
        let mut reader = BufReader::new(read_stream);
        let mut message = String::new();

        loop {
            message.clear();

            match reader.read_line(&mut message) {
                Ok(0) => {
                    println!("Server disconnected.");
                    break;
                }

                Ok(_) => {
                    print!("{}", message);
                }

                Err(e) => {
                    println!("Error receiving message: {}", e);
                    break;
                }
            }
        }
    });

    let stdin = io::stdin();
    let mut writer = stream;
    let mut rng = rand::thread_rng();
    let index = rng.gen_range(0..10);
    let name = "Wayne";

    for line in stdin.lock().lines() {
        match line {
            Ok(message) => {
                if writer.write_all(
                    format!("{}{}:{}\n",name,index, message).as_bytes() // can i send  an object through a stream ? 
                ).is_err() {
                    println!("Failed to send message.");
                    break;
                }
            }
            Err(e) => {
                println!("Input error: {}", e);
                break;
            }
        }
    }
}
