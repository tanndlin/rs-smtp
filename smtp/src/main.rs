// https://datatracker.ietf.org/doc/html/rfc5321

use std::sync::{Arc, Mutex};

use amiquip::{Connection, QueueDeclareOptions};

use crate::smtp::SMTPServer;

mod smtp;
mod util;

fn main() {
    let mut connection = loop {
        match Connection::insecure_open("amqp://rabbitmq") {
            Ok(c) => break c,
            Err(e) => {
                eprintln!("RabbitMQ not ready ({e}), retrying...");
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
    };

    let channel = connection.open_channel(None).unwrap();
    channel
        .queue_declare(
            "mail",
            QueueDeclareOptions {
                durable: true,
                ..QueueDeclareOptions::default()
            },
        )
        .unwrap();
    channel.close().unwrap();

    let connection = Arc::new(Mutex::new(connection));
    let bind = "0.0.0.0:2525".parse().expect("Invalid address");

    let Err(e) = SMTPServer::new(bind, connection).listen();
    panic!("Failed to listen for incoming connections: {e}");
}
