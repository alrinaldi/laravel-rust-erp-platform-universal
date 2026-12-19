// SPDX-License-Identifier: AGPL-3.0-or-later
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub trait Scanner {
    fn clean(&self, bytes: &[u8]) -> impl Future<Output = laravel::Result<bool>> + Send;
}

pub struct Clamd<'a>(pub &'a str);
impl Scanner for Clamd<'_> {
    async fn clean(&self, bytes: &[u8]) -> laravel::Result<bool> {
        let result = tokio::time::timeout(Duration::from_secs(10), async {
            let mut socket = tokio::net::UnixStream::connect(self.0).await?;
            socket.write_all(b"zINSTREAM\0").await?;
            for chunk in bytes.chunks(65536) {
                socket.write_u32(chunk.len() as u32).await?;
                socket.write_all(chunk).await?;
            }
            socket.write_u32(0).await?;
            let mut response = Vec::new();
            while response.len() < 1024 {
                let b = socket.read_u8().await?;
                if b == 0 {
                    break;
                }
                response.push(b);
            }
            Ok::<_, std::io::Error>(response)
        })
        .await;
        match result {
            Ok(Ok(reply)) if reply == b"stream: OK" => Ok(true),
            Ok(Ok(reply)) if reply.ends_with(b" FOUND") => Ok(false),
            _ => Err(laravel::abort(503)),
        }
    }
}
