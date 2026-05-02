use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

const INITIAL_TV_CHANNEL: i32 = 10;
const CHANNEL_CHANGES: [(&str, i32); 5] = [
    ("Alice", 11),
    ("Bob", 12),
    ("Charlie", 13),
    ("David", 14),
    ("Eve", 15),
];

// Each person tries to use the same remote control to change the TV channel.
async fn person(remote_arc: Arc<Mutex<i32>>, name: &'static str, new_channel: i32) {
    // Wait until no other task is using the remote, then lock it.
    // The returned guard gives this task temporary mutable access to the channel.
    let mut real_remote = remote_arc.lock().await;

    // Only one task can reach this assignment at a time because the mutex is locked.
    *real_remote = new_channel;
    println!("{} changed the channel to {}", name, new_channel);

    // Keep the lock for a moment so the example clearly shows tasks taking turns.
    sleep(Duration::from_secs(5)).await;
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Store the shared TV channel inside an async mutex.
    // Arc lets multiple spawned tasks share ownership of that mutex.
    let remote = Arc::new(Mutex::new(INITIAL_TV_CHANNEL));

    let mut task_handles = Vec::new();

    // Start one task per person. Each task tries to change the same shared channel.
    for (name, new_channel) in CHANNEL_CHANGES {
        task_handles.push(tokio::spawn(person(Arc::clone(&remote), name, new_channel)));
    }

    // Await every task so the program does not exit before the spawned work finishes.
    for handle in task_handles {
        handle.await?;
    }

    Ok(())
}
