use tokio::sync::broadcast;
use tokio::time::{sleep, Duration};

const ANNOUNCEMENTS: [&str; 4] = [
    "Doors opening",
    "Train arriving",
    "Please stand clear",
    "Service complete",
];

// Each listener gets its own receiver and sees every message sent after it subscribed.
async fn listener(
    name: &'static str,
    mut receiver: broadcast::Receiver<&'static str>,
) -> Result<(), broadcast::error::RecvError> {
    loop {
        match receiver.recv().await {
            Ok(message) => println!("{name} heard: {message}"),
            Err(broadcast::error::RecvError::Closed) => {
                println!("{name}: announcement channel closed");
                return Ok(());
            }
            Err(error) => return Err(error),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (sender, receiver_one) = broadcast::channel(16);
    let receiver_two = sender.subscribe();

    let platform_handle = tokio::spawn(listener("Platform speaker", receiver_one));
    let mobile_handle = tokio::spawn(listener("Mobile app", receiver_two));

    for announcement in ANNOUNCEMENTS {
        sleep(Duration::from_millis(400)).await;
        let listener_count = sender.send(announcement)?;
        println!("Dispatcher sent '{announcement}' to {listener_count} listeners");
    }

    // Dropping the final sender closes the broadcast channel.
    drop(sender);

    platform_handle.await??;
    mobile_handle.await??;

    Ok(())
}
