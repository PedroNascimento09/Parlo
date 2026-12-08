// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

impl Drop for Synth {
    fn drop(&mut self) {
        if self.running() {
            let _ = self.shutdown();
        }
        self.inner.dead.store(true, Ordering::SeqCst);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn read_line(lines: &Receiver<String>, timeout: Duration) -> Result<String, String> {
    match lines.recv_timeout(timeout) {
        Ok(line) if line.len() <= MAX_REPLY => Ok(line),
        Ok(_) => Err("the speech engine sent a reply larger than 64 MB".to_string()),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
            "the speech engine did not answer within {} seconds",
            timeout.as_secs()
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err("the speech engine exited before answering".to_string())
        }
    }
}
