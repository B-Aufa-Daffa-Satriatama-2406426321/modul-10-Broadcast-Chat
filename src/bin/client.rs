use futures_util::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), tokio_websockets::Error> {
    let (mut ws_stream, _) =
        ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
            .connect()
            .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    loop {
        tokio::select! {
            line = stdin.next_line() => {
                match line? {
                    Some(text) => {
                        ws_stream.send(Message::text(text)).await?;
                    }
                    None => break,
                }
            }
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if msg.is_close() {
                            break;
                        }

                        if let Some(text) = msg.as_text() {
                            if let Some((addr, message)) = text.split_once(": ") {
                                if let Some((ip, port)) = addr.rsplit_once(':') {
                                    println!("from {ip}:{port} '{message}'");
                                }
                            } else {
                                println!("from {text}");
                            }
                        }
                    }
                    None => break,
                    Some(Err(e)) => return Err(e),
                }
            }
        }
    }

    Ok(())
}