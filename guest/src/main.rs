#![no_std]
#![no_main]

extern crate alloc;
extern crate hyperlight_guest_bin;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use hyperlight_common::flatbuffer_wrappers::function_call::FunctionCall;
use hyperlight_common::flatbuffer_wrappers::guest_error::ErrorCode;
use hyperlight_guest::bail;
use hyperlight_guest::error::Result;
use hyperlight_guest_bin::{guest_function, host_function};

// Host function: prints a message on the host's stdout (registered in the hostby default)
#[host_function("HostPrint")]
fn host_print(msg: String) -> i32;

/// Guest function callable by the host.
/// Calls HostAdd to add two numbers, prints the result via HostPrint,
/// and returns it.
#[guest_function("Add")]
fn add(a: i32, b: i32) -> Result<i32> {
    // Declare the host-side addition function
    #[host_function("HostAdd")]
    fn host_add(a: i32, b: i32) -> Result<i32>;

    // Ask the host to perform the addition
    let result = host_add(a, b)?;

    // Print the result via the host's default print function
    host_print(format!("{} + {} = {}\n", a, b, result));

    Ok(result)
}

#[unsafe(no_mangle)]
pub extern "C" fn hyperlight_main() {
    // No initialisation needed for this simple demo
}

#[unsafe(no_mangle)]
pub fn guest_dispatch_function(function_call: FunctionCall) -> Result<Vec<u8>> {
    // Fallback for any unregistered guest function calls
    let function_name = function_call.function_name;
    bail!(ErrorCode::GuestFunctionNotFound => "{function_name}");
}
