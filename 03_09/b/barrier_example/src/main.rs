use std::sync::Arc;

use tokio::sync::{Barrier, BarrierWaitResult, Notify};
use tokio::time::{sleep, Duration};

const CANS_PER_BATCH: usize = 12;
const TOTAL_CANS: usize = 60;

// Each task represents one can waiting until a full batch reaches the barrier.
async fn wait_for_full_batch(barrier: Arc<Barrier>, notify: Arc<Notify>) -> BarrierWaitResult {
    println!("Waiting at barrier");
    let wait_result = barrier.wait().await;
    println!("Passed barrier");

    // Exactly one task in each batch becomes the leader.
    // That leader wakes main so the next batch can be spawned.
    if wait_result.is_leader() {
        notify.notify_one();
    }

    wait_result
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The barrier opens only after CANS_PER_BATCH tasks are waiting at it.
    let barrier = Arc::new(Barrier::new(CANS_PER_BATCH));

    // Notify is used as a signal from the batch leader back to main.
    let notify = Arc::new(Notify::new());

    // Allow main to spawn the first batch immediately.
    notify.notify_one();

    let mut task_handles = Vec::new();

    for can_count in 0..TOTAL_CANS {
        // At the start of each batch, wait until the previous batch leader
        // says that its batch has passed the barrier.
        if can_count % CANS_PER_BATCH == 0 {
            notify.notified().await;

            // Give the released batch a moment to clear before spawning the next one.
            sleep(Duration::from_millis(1)).await;
        }

        task_handles.push(tokio::spawn(wait_for_full_batch(
            Arc::clone(&barrier),
            Arc::clone(&notify),
        )));
    }

    let mut num_of_leaders = 0;

    for handle in task_handles {
        // Await each task and propagate any task panic/cancellation error.
        let wait_result = handle.await?;

        if wait_result.is_leader() {
            num_of_leaders += 1;
        }
    }

    println!("Number of leaders: {}", num_of_leaders);

    Ok(())
}
