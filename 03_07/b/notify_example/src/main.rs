use std::sync::Arc;

use tokio::sync::Notify;
use tokio::time::{sleep, Duration};

// This async task represents the work that happens before a package is ready.
async fn order_package(package_delivered: Arc<Notify>) {
    // Simulate the time it takes before the warehouse starts processing.
    sleep(Duration::from_secs(2)).await;
    println!("Find package in warehouse");

    println!("Ship package");

    // Simulate delivery time, then wake one task waiting on this notification.
    sleep(Duration::from_secs(2)).await;
    println!("Package delivered");
    package_delivered.notify_one();
}

// This async task waits until the package has been delivered before grabbing it.
async fn grab_package(package_delivered: Arc<Notify>) {
    // Wait until another task calls notify_one on the shared Notify.
    package_delivered.notified().await;
    println!("Look outside for package");
    sleep(Duration::from_secs(2)).await;
    println!("Grab package");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Notify is a lightweight async signal. Arc lets both spawned tasks share it.
    let package_delivered = Arc::new(Notify::new());

    // Start the producer task: it eventually announces that delivery happened.
    let order_package_handle = tokio::spawn(order_package(Arc::clone(&package_delivered)));

    // Start the consumer task: it blocks asynchronously until notified.
    let grab_package_handle = tokio::spawn(grab_package(Arc::clone(&package_delivered)));

    // Await both JoinHandles so main does not exit before the tasks finish.
    // The ? operator returns any task panic/cancellation error from main.
    order_package_handle.await?;
    grab_package_handle.await?;

    Ok(())
}
