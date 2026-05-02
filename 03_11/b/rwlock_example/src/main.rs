use std::sync::Arc;

use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

const DOCUMENT_WORDS: &str =
    "I can read and write a b c d e f g h i j k l m n o p q r s t u v w x y z";

// Reader tasks can share the read lock with other readers.
async fn read_from_document(id: i32, document: Arc<RwLock<String>>) {
    let reader = document.read().await;

    println!("reader_{}: {}", id, reader);
}

// Writer tasks need exclusive access before changing the document.
async fn write_to_document(document: Arc<RwLock<String>>, new_string: &'static str) {
    let mut writer = document.write().await;
    writer.push_str(new_string);
    writer.push(' ');
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The shared document starts empty. RwLock allows many readers or one writer.
    let document = Arc::new(RwLock::new("".to_string()));

    let mut handles = Vec::new();

    for new_string in DOCUMENT_WORDS.split_whitespace() {
        handles.push(tokio::spawn(read_from_document(1, Arc::clone(&document))));

        handles.push(tokio::spawn(write_to_document(
            Arc::clone(&document),
            new_string,
        )));

        // Give the writer a chance to run before spawning the next readers.
        sleep(Duration::from_millis(1)).await;

        handles.push(tokio::spawn(read_from_document(2, Arc::clone(&document))));
        handles.push(tokio::spawn(read_from_document(3, Arc::clone(&document))));
    }

    for handle in handles {
        handle.await?;
    }

    Ok(())
}
