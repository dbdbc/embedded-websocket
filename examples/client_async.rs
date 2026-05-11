use std::error::Error;

use bytes::BytesMut;
use futures::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_util::codec::Framed;

use crate::common::MyCodec;
use embedded_websocket::{
    WebSocketClient, WebSocketCloseStatusCode, WebSocketOptions, WebSocketSendMessageType,
    framer_async::{Framer, FramerError, FramerStream, ReadResult},
};

mod common;

#[tokio::main]
async fn main() -> Result<(), FramerError<impl Error>> {
    // Connect to a peer
    let address = "127.0.0.1:1337";
    let mut buffer = [0u8; 4000];
    let stream = TcpStream::connect(address).await.map_err(FramerError::Io)?;
    let codec = MyCodec::new();
    let mut stream = Wrapped(Framed::new(stream, codec));
    let websocket = WebSocketClient::new_client(rand::rng());

    // initiate a websocket opening handshake
    let websocket_options = WebSocketOptions {
        path: "/chat",
        host: "localhost",
        origin: "http://localhost:1337",
        sub_protocols: None,
        additional_headers: None,
    };

    let mut framer = Framer::new(websocket);

    framer
        .connect(&mut stream, &mut buffer, &websocket_options)
        .await?;

    println!("ws handshake complete");

    framer
        .write(
            &mut stream,
            &mut buffer,
            WebSocketSendMessageType::Text,
            true,
            "Hello, world".as_bytes(),
        )
        .await?;

    println!("sent message");

    while let Some(read_result) = framer.read(&mut stream, &mut buffer).await {
        let read_result = read_result?;
        match read_result {
            ReadResult::Text(text) => {
                println!("received text: {text}");

                framer
                    .close(
                        &mut stream,
                        &mut buffer,
                        WebSocketCloseStatusCode::NormalClosure,
                        None,
                    )
                    .await?
            }
            _ => { // ignore other kinds of messages
            }
        }
    }

    println!("closed");
    Ok(())
}

struct Wrapped(Framed<TcpStream, MyCodec>);

impl FramerStream for Wrapped {
    type Error = std::io::Error;

    type NextItem = BytesMut;

    type Next<'a> = futures::stream::Next<'a, Framed<TcpStream, MyCodec>>;

    type Send<'a, 'b> = futures::sink::Send<'a, Framed<TcpStream, MyCodec>, &'b [u8]>;

    type Flush<'a> = futures::sink::Flush<'a, Framed<TcpStream, MyCodec>, &'static [u8]>;

    fn send<'a, 'b>(&'a mut self, item: &'b [u8]) -> Self::Send<'a, 'b> {
        self.0.send(item)
    }

    fn flush(&mut self) -> Self::Flush<'_> {
        self.0.flush()
    }

    fn next(&mut self) -> Self::Next<'_> {
        self.0.next()
    }
}
