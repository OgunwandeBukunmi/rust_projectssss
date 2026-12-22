// use std::io::{Read,Write};
// use std::net::{TcpListener, TcpStream};

// fn handle_client(mut stream: TcpStream) {
//     let mut buffer = [0; 512];
//     stream.read(&mut buffer).unwrap();
//     println!("Received: {}", String::from_utf8_lossy(&buffer));
//     stream.write_all(b"Hello from Rust server!").unwrap();
// }

// fn main() {
//     let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
//     println!("Server listening on port 7878...");

//     for stream in listener.incoming(){
//         match stream {
//             Ok(stream) => {
//                 println!("New connection established!");
//                 handle_client(stream);
//             }
//             Err(e) => {
//                 println!("Connection failed: {}", e);
//             }
//         }
//     }
// }

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

type Clients = Arc<Mutex<Vec<TcpStream>>>;

fn handle_client(stream: TcpStream, clients: Clients) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());

    clients.lock().unwrap().push(stream.try_clone().unwrap());

    let mut message = String::new();

    loop {
        message.clear();

        match reader.read_line(&mut message) {
            Ok(0) => {
                println!("A client disconnected.");
                break;
            }

            Ok(_) => {
                let message = message.trim_end().to_string();

                println!("Received: {}", message);

                let mut clients = clients.lock().unwrap();

                clients.retain_mut(|client| {
                    if client.write_all(
                        format!("{}\n", message).as_bytes()
                    ).is_ok() {
                        true
                    } else {
                        false
                    }
                });
            }

            Err(e) => {
                println!("Error reading message: {}", e);
                break;
            }
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    let clients: Clients = Arc::new(Mutex::new(Vec::new()));

    println!("Server listening on port 7878...");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New connection established!");

                let clients = Arc::clone(&clients);

                thread::spawn(move || {
                    handle_client(stream, clients);
                });
            }

            Err(e) => {
                println!("Connection failed: {}", e);
            }
        }
    }
}

