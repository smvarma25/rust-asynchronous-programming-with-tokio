# Rust Async Tokio Sample Code Notes

This file is a running log of the source-code explanations covered during the lessons. When the final lesson is complete, these notes can be turned into a polished Word document.

## 02_05/b/spawning_tasks_example/src/main.rs

### Main Concept

This sample demonstrates how to run async tasks concurrently with `tokio::spawn` and how to run blocking work safely with `tokio::task::spawn_blocking`.

### How The Code Works

- `blocking_call` simulates slow blocking work by sleeping the current operating-system thread for five seconds.
- `spawn_blocking` runs `blocking_call` on Tokio's blocking thread pool instead of on the async worker threads.
- `async_call` uses `tokio::time::sleep`, which waits asynchronously and lets other tasks continue running.
- The loop spawns multiple async calls, storing each `JoinHandle` in a vector.
- Awaiting each async task handle ensures all spawned async work completes before `main` exits.
- Awaiting the blocking task handle retrieves the `String` returned by `blocking_call`.
- Returning `Result` from `main` allows task join errors to be propagated with `?`.

### Key Takeaway

Use `tokio::spawn` for async work and `spawn_blocking` for blocking work that would otherwise stall Tokio's async runtime threads.

## 03_03/b/mutex_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::Mutex`, which protects shared data so only one async task can mutate it at a time.

### How The Code Works

- `INITIAL_TV_CHANNEL` stores the starting channel.
- `CHANNEL_CHANGES` lists the people and the channels they want to switch to.
- `Arc<Mutex<i32>>` lets multiple spawned tasks share one protected TV channel value.
- `person` waits for the mutex with `remote_arc.lock().await`.
- The returned mutex guard gives that task temporary mutable access to the channel.
- While one task holds the guard, other tasks trying to lock the mutex must wait asynchronously.
- The channel is changed by assigning through the guard with `*real_remote = new_channel`.
- The sleep after the assignment keeps the lock held for a few seconds, making the turn-taking behavior obvious.
- `main` spawns one task for each person, then awaits every task handle.

### Key Takeaway

Use an async mutex when multiple async tasks need shared mutable access to the same data and that access must happen one task at a time.

## 03_05/b/semaphore_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::Semaphore`, which limits how many async tasks may enter a section of work at the same time.

### How The Code Works

- `NUM_OF_TELLERS` controls how many people can be served concurrently.
- `NUM_OF_PEOPLE` controls how many customer tasks are spawned.
- `Arc<Semaphore>` lets every customer task share the same permit pool.
- `person` represents one customer waiting in line.
- `teller` calls `semaphore.acquire().await` to request one permit.
- If all permits are already taken, the task waits asynchronously until a permit becomes available.
- The acquired permit is held while the customer is being served.
- When `_permit` goes out of scope, the permit is returned automatically.
- `handle.await??` first checks whether the Tokio task joined successfully, then checks whether acquiring the semaphore permit succeeded.

### Key Takeaway

Use a semaphore when you want many tasks to exist, but only a limited number of them may perform a certain operation at the same time.

## 03_07/b/notify_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::Notify`, which lets one async task wait until another task sends a signal.

### How The Code Works

- `Arc<Notify>` lets multiple tasks share the same notification object.
- `order_package` acts like the producer task. It simulates finding, shipping, and delivering a package.
- `grab_package` acts like the consumer task. It waits at `package_delivered.notified().await` until delivery is announced.
- `notify_one()` wakes one task that is waiting on the shared `Notify`.
- `tokio::spawn` runs both async functions concurrently.
- Awaiting the task handles keeps `main` alive until both tasks finish.

### Key Takeaway

Use `Notify` when one async task needs to pause until another async task says, "You can continue now."

## 03_09/b/barrier_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::Barrier`, which makes a group of async tasks wait until a fixed number of tasks have all reached the same point.

### How The Code Works

- `CANS_PER_BATCH` controls how many tasks must reach the barrier before the batch can continue.
- `TOTAL_CANS` controls how many total tasks are spawned.
- `Arc<Barrier>` lets all spawned tasks share the same barrier.
- `Arc<Notify>` lets a batch leader signal `main` when one batch has passed the barrier.
- `wait_for_full_batch` represents one task waiting at the barrier.
- `barrier.wait().await` pauses the task until enough tasks have arrived.
- `BarrierWaitResult::is_leader()` identifies the one task chosen as the leader for that released batch.
- The leader calls `notify.notify_one()` so `main` can spawn the next batch.
- `main` stores each `JoinHandle`, then awaits them and counts how many leaders were created.

### Key Takeaway

Use `Barrier` when a group of async tasks must meet at the same checkpoint before any of them continue.

## 03_11/b/rwlock_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::RwLock`, which allows many async readers at the same time or one async writer with exclusive access.

### How The Code Works

- `DOCUMENT_WORDS` contains the words that will be appended to the shared document.
- `Arc<RwLock<String>>` lets all spawned tasks share one protected `String`.
- `read_from_document` calls `document.read().await` to get a read guard.
- Multiple reader tasks can hold read guards at the same time, as long as no writer holds the write lock.
- `write_to_document` calls `document.write().await` to get a write guard.
- A writer gets exclusive access, so no readers or other writers can access the document while it is changing the string.
- The writer appends the new word and a space to the shared document.
- `main` alternates between spawning reader tasks and writer tasks, giving the writer a brief chance to run before spawning more readers.
- Each task returns a `JoinHandle`, and `main` awaits every handle before exiting.
- Returning `Result` from `main` lets task join errors be propagated with `?`.

### Key Takeaway

Use an async read-write lock when shared data is read often but only occasionally changed. It gives better concurrency than a mutex when many readers can safely read at the same time.

## 04_01/b/oneshot_channel_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::oneshot`, which sends exactly one value from one task to one receiver.

### How The Code Works

- `oneshot::channel()` creates a sender and receiver pair.
- `prepare_order` receives the sender and simulates work with `sleep`.
- `sender.send(meal)` sends the final value and consumes the sender.
- Because a oneshot sender can only send once, it is useful for a single completion result.
- `receiver.await` waits until the value arrives or the sender is dropped.
- `tokio::spawn` runs the kitchen task while `main` waits as the customer.
- Awaiting the task handle ensures the spawned task finished before the program exits.

### Key Takeaway

Use a oneshot channel when one task needs to return one final answer to another task.

## 04_01/b/mpsc_channel_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::mpsc`, which allows multiple producers to send many messages to one consumer.

### How The Code Works

- `mpsc::channel(5)` creates a bounded channel with room for five queued messages.
- The sender can be cloned, so several producer tasks can send into the same channel.
- `producer` sends several job messages with `sender.send(job).await`.
- If the buffer is full, `send().await` waits asynchronously until the receiver makes space.
- `receiver.recv().await` receives one message at a time.
- The receiver loop uses `while let Some(job)` so it stops automatically when all senders are dropped.
- `drop(sender)` removes `main`'s extra sender, allowing the receiver to finish after the producers complete.
- `handle.await??` first checks whether the spawned task joined successfully, then checks whether the producer returned a channel send error.

### Key Takeaway

Use an mpsc channel for work queues, pipelines, and producer-consumer patterns where many tasks send messages to one receiving task.

## 04_01/b/watch_channel_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::watch`, which stores the latest value and notifies receivers whenever that value changes.

### How The Code Works

- `watch::channel(initial_value)` creates a sender and a receiver with an initial value already available.
- Receivers can call `borrow()` to look at the current value immediately.
- `dashboard` uses `receiver.changed().await` to wait for the next update.
- `borrow_and_update()` reads the current value and marks it as seen by that receiver.
- Each receiver tracks changes independently.
- If several updates happen very quickly, a watch receiver may skip older values and only observe the newest value.
- The sender calls `send(temperature)` to replace the stored value and notify receivers.
- Dropping the sender closes the channel, allowing receiver loops to stop cleanly.

### Key Takeaway

Use a watch channel when tasks care about the most recent state, not every historical message.

## 04_01/b/broadcast_channel_example/src/main.rs

### Main Concept

This sample demonstrates `tokio::sync::broadcast`, which sends each message to every active receiver.

### How The Code Works

- `broadcast::channel(16)` creates a channel that can retain up to sixteen messages for receivers.
- `sender.subscribe()` creates an additional receiver.
- Each receiver has its own position in the broadcast message stream.
- `sender.send(announcement)` sends the same announcement to all active receivers.
- The returned `listener_count` tells how many receivers received the message.
- `listener` loops on `receiver.recv().await`.
- When the sender is dropped, receivers get `RecvError::Closed` and exit cleanly.
- A receiver can get `RecvError::Lagged` if it falls too far behind and the channel overwrites old messages.

### Key Takeaway

Use a broadcast channel when every subscriber should receive the same stream of messages, such as announcements, events, or notifications.
