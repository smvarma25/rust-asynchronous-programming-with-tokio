use std::sync::Arc;

use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};

const NUM_OF_TELLERS: usize = 4;
const NUM_OF_PEOPLE: usize = 10;

// Each person is a separate async task waiting to be served.
async fn person(semaphore: Arc<Semaphore>, name: String) -> Result<(), tokio::sync::AcquireError> {
    println!("{} is waiting in line", name);

    // Each person tries to get service from the shared group of tellers.
    teller(semaphore, name).await
}

async fn teller(
    semaphore: Arc<Semaphore>,
    customer: String,
) -> Result<(), tokio::sync::AcquireError> {
    // Acquire one permit before serving the customer. If all permits are taken,
    // this task waits here asynchronously without blocking a runtime thread.
    let _permit = semaphore.acquire().await?;

    sleep(Duration::from_secs(2)).await;
    println!("\n{} is being served by the teller", customer);
    sleep(Duration::from_secs(5)).await;
    println!("{} has finished being served", customer);

    // _permit is returned automatically here, allowing another customer in.
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The semaphore starts with four permits, so up to four people can be
    // served at the same time.
    let semaphore = Arc::new(Semaphore::new(NUM_OF_TELLERS));

    let mut people_handles = Vec::new();

    // Spawn ten customers. They all run concurrently, but the semaphore limits
    // how many can enter the teller section at once.
    for num in 0..NUM_OF_PEOPLE {
        people_handles.push(tokio::spawn(person(
            Arc::clone(&semaphore),
            format!("Person {}", num),
        )));
    }

    // Wait for every customer task to complete before ending the program.
    for handle in people_handles {
        handle.await??;
    }

    Ok(())
}
