use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::any::Any;

pub type PackageFactory = fn(Vec<u8>) -> Box<dyn Any>;

pub struct PackageRegistry {
    factories: HashMap<char, PackageFactory>,
}

impl PackageRegistry {
    pub fn new() -> Self {
        Self {
            factories: HashMap::new(),
        }
    }

    pub fn register(&mut self, package_type: char, factory: PackageFactory) {
        self.factories.insert(package_type, factory);
    }

    pub fn create(&self, package_type: char, data: Vec<u8>) -> Option<Box<dyn Any>> {
        self.factories.get(&package_type).map(|factory| factory(data))
    }
}

pub trait Package {
    fn package_type() -> char;
    fn register_package_type(registry: &mut PackageRegistry);
    fn serialize_body(&self) -> Vec<u8>;
    fn deserialize_body(data: Vec<u8>) -> Self;
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct MessagePackage {
    body: String,
}

impl MessagePackage{
    fn factory(data: Vec<u8>) -> Box<dyn Any> {
        Box::new(Self::deserialize_body(data))
    }
}

impl Package for MessagePackage {
    fn package_type() -> char {
        'm'
    }
    
    fn register_package_type(registry: &mut PackageRegistry) {
        registry.register(Self::package_type(), Self::factory);
    }

    fn serialize_body(&self) -> Vec<u8> {
        bincode::serialize(self).unwrap_or_default()
    }

    fn deserialize_body(data: Vec<u8>) -> Self {
        bincode::deserialize(&data).unwrap_or_else(|_| {
            Self {
                body: String::new(),
            }
        })
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct PackageHeader {
    package_type: char,
    time_sent: u128,
}

impl PackageHeader {
    pub fn package_header_size() -> usize {
        std::mem::size_of::<PackageHeader>()
    }
    pub fn new() -> Self {
        PackageHeader {
            package_type: 'a',
            time_sent: 0,
        }
    }
    pub fn serialize_header(&self) -> Vec<u8> {
        if let Ok(buffer) = bincode::serialize(self) {
            buffer
        }
        else {
            vec![]
        }
    }
    pub fn deserialize_header(data: Vec<u8>) -> Self {
        if let Ok(header) = bincode::deserialize(&data) {
            header
        }
        else {
            Self::new()
        }
    }
    pub fn package_type(&self) -> char {
        self.package_type
    }
    pub fn set_package_type(&mut self, package_type: char) {
        self.package_type = package_type;
    }
    pub fn time_sent(&self) -> u128 {
        self.time_sent
    }
    pub fn set_time(&mut self) {
        self.time_sent = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("System time occurs before the start of the UNIX Epoch time.")
            .as_millis();
    }
}

pub async fn send_package<T>(socket: &std::sync::Arc<tokio::net::UdpSocket>, addr: &core::net::SocketAddr, header: &PackageHeader, package: &T) -> std::io::Result<usize>
    where T: Package {
    let ser_head = header.serialize_header();
    let ser_body = package.serialize_body();
    println!("{}", ser_head.len() + ser_body.len());
    let ser_package = [ser_head, ser_body].concat();
    println!("{:?}", ser_package);

   socket.send_to(&ser_package, addr).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_serialize_and_deserialize() {
        let msg: MessagePackage = MessagePackage {
            body: String::from("This is a test"),
        };
        let msg_clone = msg.clone();
        println!("{:?}, {:?}", msg, msg_clone);
        let data: Vec<u8> = msg.serialize_body();
        println!("{:?}", data);
        let msg = <MessagePackage as Package>::deserialize_body(data);

        assert_eq!(msg, msg_clone);
    }

    #[test]
    fn header_serialize_and_deserialize() {
        let mut head: PackageHeader = PackageHeader { 
            package_type: 'a', 
            time_sent: 0
        };
        head.set_time();
        let head_clone = head.clone();
        println!("{:?}, {:?}", head, head_clone);
        let data: Vec<u8> = head.serialize_header();
        println!("{:?}", data);
        let head = PackageHeader::deserialize_header(data);

        assert_eq!(head, head_clone);
    }
}