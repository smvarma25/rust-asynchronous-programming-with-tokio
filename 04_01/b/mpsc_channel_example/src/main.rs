use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

const PRODUCER_COUNT: usize = 3;
const JOBS_PER_PRODUCER: usize = 4;

// Multiple producer tasks can send work into the same channel.
async fn producer(
    id: usize,
    sender: mpsc::Sender<String>,
) -> Result<(), mpsc::error::SendError<String>> {
    for job_id in 1..=JOBS_PER_PRODUCER {
        let job = format!("producer {id} sent job {job_id}");
        sender.send(job).await?;
        sleep(Duration::from_millis(150)).await;
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A bounded mpsc channel applies backpressure when the buffer fills up.
    let (sender, mut receiver) = mpsc::channel(5);

    let mut producer_handles = Vec::new();

    for id in 1..=PRODUCER_COUNT {
        producer_handles.push(tokio::spawn(producer(id, sender.clone())));
    }

    // Drop main's sender so the receiver can finish after producers complete.
    drop(sender);

    while let Some(job) = receiver.recv().await {
        println!("Worker received: {}", job);
    }

    for handle in producer_handles {
        handle.await??;
    }

    println!("Worker: all senders are closed");

    Ok(())
}
