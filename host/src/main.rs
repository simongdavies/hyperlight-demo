use hyperlight_host::{GuestBinary, MultiUseSandbox, UninitializedSandbox};

fn main() -> hyperlight_host::Result<()> {
    let guest_path = guest_binary_path();

    // Create an uninitialized sandbox from the guest binary
    let mut sandbox = UninitializedSandbox::new(GuestBinary::FilePath(guest_path), None)?;

    // Register a host function that the guest will call to add two numbers
    sandbox.register("HostAdd", |a: i32, b: i32| Ok(a + b))?;

    // Evolve into a multi-use sandbox (creates the micro-VM)
    let mut sandbox: MultiUseSandbox = sandbox.evolve()?;

    // Call the guest's "Add" function — it calls HostAdd, prints, and returns the result
    let result = sandbox.call::<i32>("Add", (2i32, 3i32))?;
    println!("Host received result: {result}");

    Ok(())
}

/// Resolves the guest binary path from CLI args or by looking next to the host executable.
fn guest_binary_path() -> String {
    std::env::args().nth(1).unwrap_or_else(|| {
        let exe_dir = std::env::current_exe()
            .expect("failed to determine executable path")
            .parent()
            .expect("executable has no parent directory")
            .to_path_buf();
        exe_dir
            .join("hyperlight-demo-guest")
            .to_string_lossy()
            .into_owned()
    })
}
