use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::broadcast,
};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    let (tx, _) = broadcast::channel::<String>(100);

    println!("Chat server running on 8080");

    loop {
        let (socket, addr) = listener.accept().await.unwrap();

        let tx = tx.clone();

        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            let (reader, mut writer) = socket.into_split();

            let mut lines = BufReader::new(reader).lines();

            // task for sending broadcasts to this client
            tokio::spawn(async move {
                while let Ok(msg) = rx.recv().await {
                   if writer.write_all(msg.as_bytes()).await.is_err() {
                        break;
                    }

            if writer.write_all(b"\n").await.is_err() {
                break;
            }
                    println!("Message has been broadcasted")
                }
            });

            // read messages from this client
            while let Ok(Some(line)) = lines.next_line().await {
                let message = format!("{}: {}", addr, line);
                println!("Message Received!!");
                tx.send(message).unwrap();
            }
        });
    }
}