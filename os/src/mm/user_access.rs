use super::{PTEFlags, PageTable, UserBuffer, VirtAddr};
use alloc::{string::String, vec::Vec};

const USER_LIMIT: usize = 1usize << 38;
const MAX_TRANSFER: usize = 1024 * 1024;

pub(crate) fn buffer(
    token: usize,
    pointer: *const u8,
    length: usize,
    writable: bool,
) -> Option<UserBuffer> {
    if length > MAX_TRANSFER {
        return None;
    }
    let start = pointer as usize;
    let end = start.checked_add(length)?;
    if length != 0 && (start == 0 || end > USER_LIMIT) {
        return None;
    }
    let table = PageTable::from_token(token);
    let mut slices = Vec::new();
    let mut cursor = start;
    while cursor < end {
        let address = VirtAddr::from(cursor);
        let entry = table.translate(address.floor())?;
        if !entry.is_valid()
            || !entry.flags().contains(PTEFlags::U)
            || !entry.readable()
            || (writable && !entry.writable())
        {
            return None;
        }
        let offset = address.page_offset();
        let count = (4096 - offset).min(end - cursor);
        slices.push(&mut entry.ppn().get_bytes_array()[offset..offset + count]);
        cursor += count;
    }
    Some(UserBuffer::new(slices))
}

pub(crate) fn path(token: usize, pointer: *const u8) -> Option<String> {
    let start = pointer as usize;
    let mut bytes = Vec::new();
    for offset in 0..28 {
        let address = start.checked_add(offset)?;
        let view = buffer(token, address as *const u8, 1, false)?;
        let byte = view.buffers[0][0];
        if byte == 0 {
            if bytes.is_empty() || bytes.contains(&b'/') {
                return None;
            }
            return String::from_utf8(bytes).ok();
        }
        bytes.push(byte);
    }
    None
}

pub(crate) fn user_elf(data: &[u8]) -> bool {
    if data.len() < 64
        || &data[..7] != b"\x7fELF\x02\x01\x01"
        || u16::from_le_bytes([data[16], data[17]]) != 2
        || u16::from_le_bytes([data[18], data[19]]) != 243
    {
        return false;
    }
    let word = |offset: usize| {
        let bytes: [u8; 8] = data.get(offset..offset + 8)?.try_into().ok()?;
        usize::try_from(u64::from_le_bytes(bytes)).ok()
    };
    let Some(entry) = word(24) else {
        return false;
    };
    let Some(headers) = word(32) else {
        return false;
    };
    let count = u16::from_le_bytes([data[56], data[57]]) as usize;
    if u16::from_le_bytes([data[54], data[55]]) != 56 || count == 0 || count > 32 {
        return false;
    }
    if headers
        .checked_add(count * 56)
        .is_none_or(|end| end > data.len())
    {
        return false;
    }
    let mut previous_end = 4096;
    let mut memory_size = 0usize;
    let mut executable_entry = false;
    for index in 0..count {
        let offset = headers + index * 56;
        if u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) != 1 {
            continue;
        }
        let flags = u32::from_le_bytes(data[offset + 4..offset + 8].try_into().unwrap());
        let (Some(file_offset), Some(address), Some(file_size), Some(size)) = (
            word(offset + 8),
            word(offset + 16),
            word(offset + 32),
            word(offset + 40),
        ) else {
            return false;
        };
        let Some(end) = address.checked_add(size) else {
            return false;
        };
        if size == 0 {
            continue;
        }
        if address < previous_end
            || end > 0x1000_0000
            || file_size > size
            || file_offset
                .checked_add(file_size)
                .is_none_or(|end| end > data.len())
            || flags & 7 == 0
            || (flags & 2 != 0 && flags & 4 == 0)
        {
            return false;
        }
        previous_end = (end + 4095) & !4095;
        memory_size += size;
        if memory_size > 16 * 1024 * 1024 {
            return false;
        }
        executable_entry |= flags & 1 != 0 && address <= entry && entry < end;
    }
    executable_entry
}
