use aws_sdk_sqs as sqs;

struct QueueTracker {
    queues_to_delete: i16,
    queues_to_keep: i16,
}

async fn list_queues(client: &sqs::Client) -> Result<Vec<String>, sqs::Error> {
    let resp = client.list_queues().max_results(1000).send().await?;
    // print!("List queues response: {:?}", resp);
    let mut queue_urls = resp.queue_urls.unwrap_or_default(); // Unwrap the Option and convert it to a Vec<String>
    let mut next_token = resp.next_token;
    while let Some(token) = next_token {
        print!("Next token: {}", token);
        let resp = client.list_queues().max_results(1000).next_token(token).send().await?;
        queue_urls.extend(resp.queue_urls.unwrap_or_default());
        next_token = resp.next_token;

    }
    Ok(queue_urls)
}

fn should_delete_queue(queue_url: &str) -> bool {
    queue_url.ends_with("pidbox")
}

fn mock_delete_queue(_client: &sqs::Client, queue_url: &str) -> Result<(), sqs::Error> {
    println!("Mock delete queue: {}", queue_url);
    Ok(())
}

#[::tokio::main]
async fn main() -> Result<(), sqs::Error> {

    let config = aws_config::load_from_env().await;
    let client = aws_sdk_sqs::Client::new(&config);
    let mut queue_tracker = QueueTracker {
        queues_to_delete: 0,
        queues_to_keep: 0,
    };
    match list_queues(&client).await {
        Ok(queues) => {
            for queue in queues {
                let should_delete = should_delete_queue(&queue);
                // println!("Queue: {} should delete: {}", queue, should_delete);
                if should_delete {
                    mock_delete_queue(&client, &queue)?;
                    queue_tracker.queues_to_delete += 1;
                }
                else {
                    queue_tracker.queues_to_keep += 1;
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to list queues: {:?}", e);
        }
    }
    println!("Queues to delete: {}", queue_tracker.queues_to_delete);
    println!("Queues to keep: {}", queue_tracker.queues_to_keep);
    Ok(())
}

#[cfg(test)]
mod tests {
    include!("main_tests.rs");
}

