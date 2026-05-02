use tokio::sync::oneshot;
use tokio::time::{sleep, Duration};

// A oneshot channel sends exactly one value from one task to one receiver.
async fn prepare_order(sender: oneshot::Sender<String>) {
    println!("Kitchen: preparing one order");
    sleep(Duration::from_secs(1)).await;

    let meal = "veggie burger".to_string();

    // send consumes the sender because this channel can only be used once.
    if sender.send(meal).is_err() {
        println!("Kitchen: customer left before the order was ready");
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (sender, receiver) = oneshot::channel();

    let kitchen_handle = tokio::spawn(prepare_order(sender));

    println!("Customer: waiting for my order");
    let meal = receiver.await?;
    println!("Customer: received {}", meal);

    kitchen_handle.await?;

    Ok(())
}
