use tokio::sync::broadcast;
use std::sync::OnceLock;

static TX: OnceLock<broadcast::Sender<String>> = OnceLock::new();

fn channel() -> &'static broadcast::Sender<String> {
    TX.get_or_init(|| {
        let (tx, _) = broadcast::channel(256);
        tx
    })
}

/// Subscribe to the live pipeline frame broadcast.
pub fn subscribe() -> broadcast::Receiver<String> {
    channel().subscribe()
}

/// Publish a JSON frame to all WebSocket subscribers.
pub fn publish(frame: String) {
    let _ = channel().send(frame);
}
