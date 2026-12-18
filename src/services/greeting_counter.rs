use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::redis;

const TOTAL_KEY: &str = "greetings:total";

#[async_trait]
pub trait GreetingCounter: Send + Sync {
    async fn increment(&self) -> laravel::Result<()>;

    async fn total(&self) -> laravel::Result<u64>;
}

/// Shared by every process and container that talks to the same Redis, and survives restarts.
pub struct RedisCounter;

#[singleton(as = dyn GreetingCounter)]
async fn redis_counter() -> laravel::Result<RedisCounter> {
    Ok(RedisCounter)
}

#[async_trait]
impl GreetingCounter for RedisCounter {
    async fn increment(&self) -> laravel::Result<()> {
        redis::incr(TOTAL_KEY, 1).await?;

        Ok(())
    }

    async fn total(&self) -> laravel::Result<u64> {
        match redis::get(TOTAL_KEY).await? {
            Some(total) => Ok(total.parse()?),
            None => Ok(0),
        }
    }
}

/// Lives inside one process and resets on restart: what tests need, not what production needs.
#[derive(Default)]
pub struct MemoryCounter {
    greetings: AtomicU64,
}

#[async_trait]
impl GreetingCounter for MemoryCounter {
    async fn increment(&self) -> laravel::Result<()> {
        self.greetings.fetch_add(1, Ordering::Relaxed);

        Ok(())
    }

    async fn total(&self) -> laravel::Result<u64> {
        Ok(self.greetings.load(Ordering::Relaxed))
    }
}
