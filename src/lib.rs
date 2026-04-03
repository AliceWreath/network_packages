pub mod prelude;

use crate::prelude::*;
use std::sync::{OnceLock, RwLock};

pub type PackageFactory = fn(Vec<u8>) -> Box<dyn PackageObject>;
pub struct PackageRegistry {
    factories: HashMap<char, PackageFactory>,
}

static PACKAGE_REGISTRY: OnceLock<RwLock<PackageRegistry>> = OnceLock::new();

pub fn package_registry() -> &'static RwLock<PackageRegistry> {
    PACKAGE_REGISTRY.get_or_init(|| RwLock::new(PackageRegistry::new()))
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

    pub fn register_global(package_type: char, factory: PackageFactory) {
        if let Ok(mut registry) = package_registry().write() {
            registry.register(package_type, factory);
        }
    }

    pub fn create(&self, package_type: char, data: Vec<u8>) -> Option<Box<dyn PackageObject>> {
        self.factories.get(&package_type).map(|factory| factory(data))
    }

    pub fn create_global(package_type: char, data: Vec<u8>) -> Option<Box<dyn PackageObject>> {
        if let Ok(registry) = package_registry().read() {
            registry.create(package_type, data)
        } else {
            None
        }
    }
}

pub trait PackageObject: Any {
    fn package_type(&self) -> char;
    fn serialize_body(&self) -> Vec<u8>;
    fn as_any(&self) -> &dyn Any;
}

pub trait Package: PackageObject {
    fn package_type_static() -> char where Self: Sized;

    fn factory(data: Vec<u8>) -> Box<dyn PackageObject>
    where
        Self: Sized + 'static,
    {
        Box::new(Self::deserialize_body(data))
    }

    fn register_package_type()
    where
        Self: Sized + 'static,
    {
        PackageRegistry::register_global(Self::package_type_static(), Self::factory);
    }

    fn deserialize_body(data: Vec<u8>) -> Self where Self: Sized;
}

pub fn deserialize_package(data: Vec<u8>) -> Option<Box<dyn PackageObject>> {
    if data.len() < PackageHeader::package_header_size() {
        return None;
    }
    let header = PackageHeader::deserialize_header(data[..PackageHeader::package_header_size()].to_vec());
    PackageRegistry::create_global(header.package_type(), data[PackageHeader::package_header_size()..].to_vec())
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
            package_type: ' ',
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

impl dyn Package {
    pub fn deserialize_body(data: Vec<u8>) -> Box<dyn Any> {
        if data.len() < PackageHeader::package_header_size() {
            return Box::new(());
        }
        let header = PackageHeader::deserialize_header(data[..PackageHeader::package_header_size()].to_vec());
        if let Some(package) = PackageRegistry::create_global(header.package_type(), data[PackageHeader::package_header_size()..].to_vec()) {
            package
        } else {
            Box::new(())
        }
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
    //use super::*;
}