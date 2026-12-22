use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

#[tokio::main]
async fn main() {
    let stream = TcpStream::connect("127.0.0.1:8080")
        .await
        .unwrap();

    let (reader, mut writer) = stream.into_split();

    // Receive messages
    tokio::spawn(async move {
        let mut server_lines = BufReader::new(reader).lines();

        while let Ok(Some(line)) = server_lines.next_line().await {
            println!("{}", line);
        }
    });

    // Send messages
    let stdin = tokio::io::stdin();
    let mut input_lines = BufReader::new(stdin).lines();

    while let Ok(Some(line)) = input_lines.next_line().await {
        writer
            .write_all(format!("{}\n", line).as_bytes())
            .await
            .unwrap();
    }
}