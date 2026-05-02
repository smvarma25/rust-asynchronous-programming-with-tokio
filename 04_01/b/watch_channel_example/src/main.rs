use tokio::sync::watch;
use tokio::time::{sleep, Duration};

const TEMPERATURE_READINGS: [i32; 5] = [70, 72, 75, 73, 71];

// A watch receiver observes the latest value whenever it changes.
async fn dashboard(
    name: &'static str,
    mut receiver: watch::Receiver<i32>,
) -> Result<(), watch::error::RecvError> {
    println!("{name}: starting at {} degrees", *receiver.borrow());

    while receiver.changed().await.is_ok() {
        println!(
            "{name}: updated temperature is {} degrees",
            *receiver.borrow_and_update()
        );
    }

    println!("{name}: temperature feed closed");

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (sender, receiver) = watch::channel(TEMPERATURE_READINGS[0]);

    let lobby_handle = tokio::spawn(dashboard("Lobby display", receiver.clone()));
    let kitchen_handle = tokio::spawn(dashboard("Kitchen display", receiver));

    for temperature in TEMPERATURE_READINGS.into_iter().skip(1) {
        sleep(Duration::from_millis(500)).await;
        sender.send(temperature)?;
    }

    // Dropping the sender closes the channel and lets dashboards stop cleanly.
    drop(sender);

    lobby_handle.await??;
    kitchen_handle.await??;

    Ok(())
}
