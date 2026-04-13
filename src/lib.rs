pub mod prelude;

use std::ffi::c_uchar;

use crate::prelude::*;

pub const TEXT_PACKAGE_ID: char = 'M';

#[derive(Serialize, Deserialize, Debug)]
pub struct PackageHeader {
    pub package_type: char,
    pub time_stamp: u128,
    pub header_size: usize,
}

impl PackageHeader {
    pub fn new() -> Self {
        Self {
            package_type: ' ',
            time_stamp: 0u128,
            header_size: std::mem::size_of::<PackageHeader>(),
        }
    }
    pub fn header_size() -> usize {
        std::mem::size_of::<PackageHeader>()
    }
    pub fn set_package_type(&mut self, value: char) {
        self.package_type = value;
    }
    pub fn package_type(&self) -> char {
        self.package_type
    }
    pub fn deserialize_header(buffer: &Vec<u8>) -> Self {
        if let Ok(result) = bincode::deserialize(buffer) {
            result
        } else {
            PackageHeader::new()
        }
    }
}

pub trait Package {
    type Body;

    fn new() -> Self;
    fn deserialize_header(&self, buffer: &Vec<u8>) -> PackageHeader;
    fn deserialize_body(&mut self, buffer: &Vec<u8>);
    fn deserialize_package(&mut self, buffer: &Vec<u8>);
    fn serialize_header(&self) -> Vec<u8>;
    fn serialize_body(&self) -> Vec<u8>;
    fn serialize_package(&self) -> Vec<u8>;
    fn package_type() -> char;
    fn package_header(&self) -> &PackageHeader;
    fn package_body(&self) -> &Self::Body;
    fn update_timestamp(&mut self);
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TextPackage {
    header: PackageHeader,
    text: String,
}

impl TextPackage {
    pub fn package_text(&self) -> &str {
        &self.text
    }
    pub fn set_text(&mut self, message: &str) {
        self.text = message.to_string();
    }
}

impl Package for TextPackage {
    type Body = String;

    fn new() -> Self {
        let mut preparing_package = TextPackage {
            header: PackageHeader::new(),
            text: String::from("This is default text for testing."),
        };
        preparing_package.header.set_package_type(TextPackage::package_type());
        preparing_package
    }
    fn package_type() -> char {
        TEXT_PACKAGE_ID
    }
    fn deserialize_header(&self, buffer: &Vec<u8>) -> PackageHeader {
        if let Ok(header) = bincode::deserialize(buffer) {
            header
        } else {
            PackageHeader::new()
        }
    }
    fn deserialize_body(&mut self, buffer: &Vec<u8>) {
        if let Ok(body) = bincode::deserialize(buffer) {
            self.text = body;
        } else {
            self.text = String::from("");
        }
    }
    fn deserialize_package(&mut self, buffer: &Vec<u8>) {
        if let Ok(result) = bincode::deserialize::<TextPackage>(buffer.as_slice()) {
            *self = result;
        } else {
            *self = Self::new();
        }
    }
    fn serialize_body(&self) -> Vec<u8> {
        if let Ok(serialized_body) = bincode::serialize(&self.text) {
            serialized_body
        } else {
            vec![0u8]
        }
    }
    fn serialize_header(&self) -> Vec<u8> {
        if let Ok(serialized_header) = bincode::serialize(&self.header) {
            serialized_header
        } else {
            vec![0u8]
        }
    }
    fn serialize_package(&self) -> Vec<u8> {
        let mut result = self.serialize_header();
        result.append(&mut self.serialize_body());
        result
    }
    fn package_header(&self) -> &PackageHeader {
        &self.header
    }
    fn update_timestamp(&mut self) {
        self.header.time_stamp = std::time::UNIX_EPOCH.elapsed().unwrap().as_millis();
    }
    fn package_body(&self) -> &Self::Body {
        &self.text
    }
}

#[repr(C)]
pub struct PackedPackage {
    array: *mut c_uchar,
    len: libc::size_t,
}

#[unsafe(no_mangle)]
pub extern "C" fn serialize_message(msg: *const std::ffi::c_char) -> PackedPackage {
    let mut package = TextPackage::new();
    package.set_text(unsafe { std::ffi::CStr::from_ptr(msg) }.to_str().unwrap_or_default());
    package.update_timestamp();
    let buffer: Vec<u8> = package.serialize_package();
    let len = buffer.len();
    let boxed_buffer: Box<[c_uchar]> = buffer.into_boxed_slice();
    PackedPackage { 
        array: Box::into_raw(boxed_buffer) as _,
        len,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_free(array: PackedPackage) {
    if !array.array.is_null(){
        unsafe {
            drop(Box::from_raw(std::slice::from_raw_parts_mut(array.array, array.len)));
        }
    }
}