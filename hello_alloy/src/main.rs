mod task1;
mod task2;
mod task3;
mod task4;
mod task5;

use std::error::Error;

use task1::task_1;
use task2::task_2;
use task3::task_3;
use task4::task_4;
use task5::task_5;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    task_1().await?;
    task_2().await?;
    task_3().await?;
    task_4().await?;
    task_5().await?;
    Ok(())
}
