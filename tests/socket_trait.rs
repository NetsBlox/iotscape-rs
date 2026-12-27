#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::string::String;
use core::time::Duration;
use iotscape::{IoTScapeService, IoTScapeServiceDescription, ServiceDefinition, SocketTrait};

#[cfg(not(feature = "std"))]
use no_std_net::SocketAddr;
#[cfg(feature = "std")]
use std::net::SocketAddr;

struct TestSocket;

impl SocketTrait for TestSocket {
    fn bind(_: &[SocketAddr]) -> Result<Self, String> {
        Ok(Self)
    }

    fn send_to(&self, buf: &[u8], _: SocketAddr) -> Result<usize, String> {
        Ok(buf.len())
    }

    fn recv(&self, _: &mut [u8]) -> Result<usize, String> {
        Err("no data".into())
    }

    fn set_read_timeout(&self, _: Option<Duration>) -> Result<(), String> {
        Ok(())
    }

    fn set_write_timeout(&self, _: Option<Duration>) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn custom_socket_can_announce() {
    let definition = ServiceDefinition {
        id: "device".into(),
        methods: Default::default(),
        events: Default::default(),
        description: IoTScapeServiceDescription {
            description: None,
            externalDocumentation: None,
            termsOfService: None,
            contact: None,
            license: None,
            version: "1".into(),
        },
    };
    let mut service = IoTScapeService::<TestSocket>::new(
        "service",
        definition,
        SocketAddr::from(([127, 0, 0, 1], 1234)),
    );
    assert!(service.announce().unwrap() > 0);
}

#[cfg(feature = "tokio")]
#[test]
fn async_socket_trait_is_accessible() {
    fn accepts_async_socket<T: iotscape::SocketTraitAsync>() {}
    accepts_async_socket::<tokio::net::UdpSocket>();
}
