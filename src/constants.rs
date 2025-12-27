// ============================================================================
// PROTOCOL Messages
// ============================================================================
// format:
// [4 bytes: message type] [4 bytes: payload length] [N bytes: payload]

// types:
// 1 = FILE_HEADER (payload: filename length + filename + file size)
// 2 = FILE_CHUNK (payload: chunk data)
// 3 = FILE_COMPLETE (payload: empty)
// 4 = ERROR (payload: error message)

pub const MSG_FILE_HEADER: u32 = 1;
pub const MSG_FILE_CHUNK: u32 = 2;
pub const MSG_FILE_COMPLETE: u32 = 3;
pub const MSG_ERROR: u32 = 4;

pub const CHUNK_SIZE: usize = 64 * 1024;
