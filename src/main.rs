pub enum GpuStatus {
    Idle,
    IsRunning,
}

pub struct Gpu {
    status: GpuStatus,
}

fn main() {
    println!("Hello, world!");
}
