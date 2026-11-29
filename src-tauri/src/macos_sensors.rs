use std::ffi::{c_char, c_void};

use crate::metrics::{FanSpeed, Temperature};

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
    fn IOServiceOpen(service: u32, task: u32, kind: u32, connection: *mut u32) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
    fn IOConnectCallStructMethod(
        connection: u32,
        selector: u32,
        input: *const SmcRequest,
        input_size: usize,
        output: *mut SmcRequest,
        output_size: *mut usize,
    ) -> i32;
}

extern "C" {
    static mach_task_self_: u32;
}

// AppleSMC structured method ABI, shared by Intel and Apple Silicon.
#[repr(C)]
#[derive(Default)]
struct SmcRequest {
    key: u32,
    version_and_padding: [u8; 8],
    power_limits: [u32; 4],
    data_size: u32,
    data_type: u32,
    attributes_and_padding: [u8; 4],
    result: u8,
    status: u8,
    command: u8,
    padding: u8,
    data: u32,
    bytes: [u8; 32],
}

const REQUEST_SIZE: usize = std::mem::size_of::<SmcRequest>();
const _: () = assert!(REQUEST_SIZE == 80);
const _: () = assert!(std::mem::offset_of!(SmcRequest, bytes) == 48);

struct Smc(u32);

impl Smc {
    fn open() -> Result<Self, Option<i32>> {
        // Matching service consumes the dictionary. Release the owned service after opening it.
        unsafe {
            let matching = IOServiceMatching(c"AppleSMC".as_ptr());
            if matching.is_null() {
                return Err(None);
            }
            let service = IOServiceGetMatchingService(0, matching);
            if service == 0 {
                return Err(None);
            }
            let mut connection = 0;
            let result = IOServiceOpen(service, mach_task_self_, 0, &mut connection);
            IOObjectRelease(service);
            if result != 0 || connection == 0 {
                return Err(Some(result));
            }
            Ok(Self(connection))
        }
    }

    fn call(&self, input: &SmcRequest) -> Option<SmcRequest> {
        let mut output = SmcRequest::default();
        let mut size = REQUEST_SIZE;
        // Both buffers are initialized and have the exact size of the private ABI.
        let result = unsafe {
            IOConnectCallStructMethod(self.0, 2, input, REQUEST_SIZE, &mut output, &mut size)
        };
        (result == 0 && size == REQUEST_SIZE && output.result == 0).then_some(output)
    }

    fn read(&self, key: [u8; 4], kind: SensorKind) -> Option<f32> {
        let mut input = SmcRequest {
            key: u32::from_be_bytes(key),
            command: 9,
            ..Default::default()
        };
        let info = self.call(&input)?;
        let data_type = info.data_type.to_be_bytes();
        match (kind, &data_type, info.data_size) {
            (SensorKind::Temperature, b"sp78", 2)
            | (SensorKind::Rpm, b"fpe2", 2)
            | (SensorKind::Temperature | SensorKind::Rpm, b"flt ", 4)
            | (SensorKind::FanCount, b"ui8 ", 1) => {}
            _ => return None,
        }
        input.command = 5;
        input.data_size = info.data_size;
        let bytes = self.call(&input)?.bytes;
        decode(data_type, &bytes)
    }
}

impl Drop for Smc {
    fn drop(&mut self) {
        // This object owns the connection returned by IOServiceOpen.
        unsafe { IOServiceClose(self.0) };
    }
}

#[derive(Clone, Copy)]
enum SensorKind {
    Temperature,
    Rpm,
    FanCount,
}

fn decode(data_type: [u8; 4], bytes: &[u8; 32]) -> Option<f32> {
    let value = match &data_type {
        b"sp78" => f32::from(i16::from_be_bytes([bytes[0], bytes[1]])) / 256.0,
        b"fpe2" => f32::from(u16::from_be_bytes([bytes[0], bytes[1]])) / 4.0,
        b"flt " => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        b"ui8 " => f32::from(bytes[0]),
        _ => return None,
    };
    value.is_finite().then_some(value)
}

pub(crate) fn read() -> Result<(Vec<Temperature>, Vec<FanSpeed>), Option<i32>> {
    let smc = Smc::open()?;
    // Probe only known thermal keys. The available subset depends on the model.
    let temperatures = [
        (
            "cpu",
            "CPU temperature",
            &[
                *b"TC0D", *b"TC0P", *b"Tp01", *b"Tp05", *b"Tp09", *b"Tp0D", *b"Tp0f", *b"Tp0j",
            ][..],
        ),
        (
            "gpu",
            "GPU temperature",
            &[*b"TG0D", *b"TG0P", *b"Tg0f", *b"Tg0j"][..],
        ),
    ]
    .into_iter()
    .filter_map(|(id, label, keys)| {
        let celsius = keys
            .iter()
            .filter_map(|&key| smc.read(key, SensorKind::Temperature))
            .filter(|value| (0.0..=150.0).contains(value) && *value != 0.0)
            .reduce(f32::max)?;
        Some(Temperature {
            id: id.into(),
            label: label.into(),
            celsius,
        })
    })
    .collect();
    let fan_count = smc.read(*b"FNum", SensorKind::FanCount).unwrap_or(0.0) as u8;
    let fans = (0..fan_count.min(10))
        .filter_map(|index| {
            let rpm = smc.read([b'F', b'0' + index, b'A', b'c'], SensorKind::Rpm)?;
            (0.0..=30_000.0).contains(&rpm).then(|| FanSpeed {
                id: format!("smc-fan-{index}"),
                label: format!("Fan {}", index + 1),
                rpm: rpm.round() as u32,
            })
        })
        .collect();
    Ok((temperatures, fans))
}
