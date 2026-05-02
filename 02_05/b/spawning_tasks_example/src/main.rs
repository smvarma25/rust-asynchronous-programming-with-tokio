use std::{thread, time};

use tokio::time::{sleep, Duration};

const NUMBER_OF_ASYNC_TASKS: i32 = 10;

// This function blocks the current OS thread, so it should not run directly
// on Tokio's async worker threads.
fn blocking_call() -> String {
    thread::sleep(time::Duration::from_secs(5));

    "Finally done".to_string()
}

async fn async_call(id: i32) {
    // Tokio's sleep yields while waiting, letting other async tasks make progress.
    sleep(Duration::from_secs(1)).await;
    println!("Async Call: ID {}", id);
}

// The macro starts a Tokio runtime and runs this async main function inside it.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Run blocking work on Tokio's dedicated blocking thread pool.
    let blocking_call_handle = tokio::task::spawn_blocking(blocking_call);

    let mut async_handles = Vec::new();
    for id in 0..NUMBER_OF_ASYNC_TASKS {
        // Spawn each async call as its own task so they can run concurrently.
        async_handles.push(tokio::spawn(async_call(id)));
    }

    // Await every async task so main does not finish before they print.
    for handle in async_handles {
        handle.await?;
    }

    // Await the blocking task's JoinHandle to get the function's return value.
    let result = blocking_call_handle.await?;
    println!("Blocking call: {}", result);

    Ok(())
}
