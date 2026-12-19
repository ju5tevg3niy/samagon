use std::fs::File;
use std::io::BufReader;
use std::io::Read;
use std::path::Path;

use anyhow::Context;

pub mod utils;

pub const ASEPRITE_HEADER_FLAG_LAYER_OPACITY_VALID: FlagsDword = FlagsDword(1);
pub const ASEPRITE_HEADER_FLAG_LAYER_BLEND_MODE_OPACITY_VALID: FlagsDword = FlagsDword(2);
pub const ASEPRITE_HEADER_FLAG_LAYER_HAS_UUID: FlagsDword = FlagsDword(4);

pub const ASEPRITE_HEADER_COLOR_DEPTH_RGBA: AsepriteWord = 32;
pub const ASEPRITE_HEADER_COLOR_DEPTH_GRAYSCALE: AsepriteWord = 16;
pub const ASEPRITE_HEADER_COLOR_DEPTH_INDEXED: AsepriteWord = 8;

pub const ASEPRITE_CHUNK_OLD_PALETTE: AsepriteWord = 0x0004;
pub const ASEPRITE_CHUNK_OLD_PALETTE_6BIT: AsepriteWord = 0x0011;
pub const ASEPRITE_CHUNK_LAYER: AsepriteWord = 0x2004;
pub const ASEPRITE_CHUNK_CEL: AsepriteWord = 0x2005;
pub const ASEPRITE_CHUNK_CEL_EXTRA: AsepriteWord = 0x2006;
pub const ASEPRITE_CHUNK_COLOR_PROFILE: AsepriteWord = 0x2007;
pub const ASEPRITE_CHUNK_EXTERNAL_FILES: AsepriteWord = 0x2008;
pub const ASEPRITE_CHUNK_MASK: AsepriteWord = 0x2016;
pub const ASEPRITE_CHUNK_PATH: AsepriteWord = 0x2017;
pub const ASEPRITE_CHUNK_TAGS: AsepriteWord = 0x2018;
pub const ASEPRITE_CHUNK_PALETTE: AsepriteWord = 0x2019;
pub const ASEPRITE_CHUNK_USER_DATA: AsepriteWord = 0x2020;
pub const ASEPRITE_CHUNK_SLICE: AsepriteWord = 0x2022;
pub const ASEPRITE_CHUNK_TILESET: AsepriteWord = 0x2023;

pub const ASEPRITE_LAYER_TYPE_NORMAL: AsepriteWord = 0;
pub const ASEPRITE_LAYER_TYPE_GROUP: AsepriteWord = 1;
pub const ASEPRITE_LAYER_TYPE_TILEMAP: AsepriteWord = 2;

pub const ASEPRITE_CEL_TYPE_RAW: AsepriteWord = 0;
pub const ASEPRITE_CEL_TYPE_LINKED_CEL: AsepriteWord = 1;
pub const ASEPRITE_CEL_TYPE_COMPRESSED_IMAGE: AsepriteWord = 2;
pub const ASEPRITE_CEL_TYPE_COMPRESSED_TILEMAP: AsepriteWord = 3;

pub const ASEPRITE_LAYER_FLAG_VISIBLE: FlagsWord = FlagsWord(1);
pub const ASEPRITE_LAYER_FLAG_EDITABLE: FlagsWord = FlagsWord(2);
pub const ASEPRITE_LAYER_FLAG_LOCK_MOVEMENT: FlagsWord = FlagsWord(4);
pub const ASEPRITE_LAYER_FLAG_BACKGROUND: FlagsWord = FlagsWord(8);
pub const ASEPRITE_LAYER_FLAG_PREFER_LINKED_CELS: FlagsWord = FlagsWord(16);
pub const ASEPRITE_LAYER_FLAG_LAYER_GROUP_DISPLAY_COLLAPSED: FlagsWord = FlagsWord(32);
pub const ASEPRITE_LAYER_FLAG_REFERENCE_LAYER: FlagsWord = FlagsWord(64);

pub const ASEPRITE_LAYER_BLEND_MODE_NORMAL: AsepriteWord = 0;
pub const ASEPRITE_LAYER_BLEND_MODE_MULTIPLY: AsepriteWord = 1;
pub const ASEPRITE_LAYER_BLEND_MODE_SCREEN: AsepriteWord = 2;
pub const ASEPRITE_LAYER_BLEND_MODE_OVERLAY: AsepriteWord = 3;
pub const ASEPRITE_LAYER_BLEND_MODE_DARKEN: AsepriteWord = 4;
pub const ASEPRITE_LAYER_BLEND_MODE_LIGHTEN: AsepriteWord = 5;
pub const ASEPRITE_LAYER_BLEND_MODE_COLOR_DODGE: AsepriteWord = 6;
pub const ASEPRITE_LAYER_BLEND_MODE_COLOR_BURN: AsepriteWord = 7;
pub const ASEPRITE_LAYER_BLEND_MODE_HARD_LIGHT: AsepriteWord = 8;
pub const ASEPRITE_LAYER_BLEND_MODE_SOFT_LIGHT: AsepriteWord = 9;
pub const ASEPRITE_LAYER_BLEND_MODE_DIFFERENCE: AsepriteWord = 10;
pub const ASEPRITE_LAYER_BLEND_MODE_EXCLUSION: AsepriteWord = 11;
pub const ASEPRITE_LAYER_BLEND_MODE_HUE: AsepriteWord = 12;
pub const ASEPRITE_LAYER_BLEND_MODE_SATURATION: AsepriteWord = 13;
pub const ASEPRITE_LAYER_BLEND_MODE_COLOR: AsepriteWord = 14;
pub const ASEPRITE_LAYER_BLEND_MODE_LUMINOSITY: AsepriteWord = 15;
pub const ASEPRITE_LAYER_BLEND_MODE_ADDITION: AsepriteWord = 16;
pub const ASEPRITE_LAYER_BLEND_MODE_SUBTRACT: AsepriteWord = 17;
pub const ASEPRITE_LAYER_BLEND_MODE_DIVIDE: AsepriteWord = 18;

pub const ASEPRITE_COLOR_PROFILE_TYPE_NONE: AsepriteWord = 0;
pub const ASEPRITE_COLOR_PROFILE_TYPE_SRGB: AsepriteWord = 1;
pub const ASEPRITE_COLOR_PROFILE_TYPE_ICC: AsepriteWord = 2;

pub const ASEPRITE_COLOR_PROFILE_FLAG_SPECIAL_FIXED_GAMMA: FlagsWord = FlagsWord(1);

pub const ASEPRITE_PALETTE_ENTRY_FLAG_HAS_NAME: FlagsWord = FlagsWord(1);

#[derive(Debug, PartialEq, Eq)]
enum PixelFormat {
    Unknown,
    Rgba,
    Grayscale,
    Indexed,
}

pub struct AsepriteParser<'reader, R> {
    reader: &'reader mut R,
    layer_has_uuid: bool,
    pixel_format: PixelFormat,
    bytes_read: usize,
}

pub type AsepriteByte = u8;

pub type AsepriteWord = u16;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct FlagsWord(pub AsepriteWord);

impl FlagsWord {
    pub fn contains(&self, other: Self) -> bool {
        let Self(left) = self;
        let Self(right) = other;
        left & right != 0
    }
}

pub type AsepriteShort = i16;

pub type AsepriteDword = u32;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct FlagsDword(pub AsepriteDword);

impl FlagsDword {
    pub fn contains(&self, other: Self) -> bool {
        let Self(left) = self;
        let Self(right) = other;
        left & right != 0
    }
}

pub type AsepriteLong = i32;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AsepriteFixed {
    pub integer: AsepriteWord,
    pub fractional: AsepriteWord,
}

pub type AsepriteFloat = f32;

pub type AsepriteDouble = f64;

pub type AsepriteQword = u64;

pub type AsepriteLong64 = i64;

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteString {
    pub length: AsepriteWord,
    pub characters: Vec<u8>,
    pub actual_string: String,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AsepritePoint {
    pub x: AsepriteLong,
    pub y: AsepriteLong,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AsepriteSize {
    pub width: AsepriteLong,
    pub height: AsepriteLong,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AsepriteRect {
    pub origin: AsepritePoint,
    pub size: AsepriteSize,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AsepritePixel {}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AsepriteTile {}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AsepriteUUID(pub [u8; 16]);

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteHeader {
    pub file_size: AsepriteDword,
    pub magic: AsepriteWord,
    pub frame_count: AsepriteWord,
    pub width: AsepriteWord,
    pub height: AsepriteWord,
    pub color_depth: AsepriteWord,
    pub flags: FlagsDword,
    pub speed_ms_deprecated: AsepriteWord,
    pub zero_dword1: AsepriteDword,
    pub zero_dword2: AsepriteDword,
    pub palette_entry: AsepriteByte,
    pub ignored_bytes: [u8; 3],
    pub color_count: AsepriteWord,
    pub pixel_width: AsepriteByte,
    pub pixel_height: AsepriteByte,
    pub grid_x: AsepriteShort,
    pub grid_y: AsepriteShort,
    pub grid_width: AsepriteWord,
    pub grid_height: AsepriteWord,
    pub zero_reserved: [u8; 84],
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameHeader {
    pub size_bytes: AsepriteDword,
    pub magic: AsepriteWord,
    pub chunk_count_old: AsepriteWord,
    pub duration_milliseconds: AsepriteWord,
    pub zero_reserved: [u8; 2],
    pub chunk_count_new: AsepriteDword,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameChunkHeader {
    pub size: AsepriteDword,
    pub chunk_type: AsepriteWord,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepritePaletteColor {
    pub red: AsepriteByte,
    pub green: AsepriteByte,
    pub blue: AsepriteByte,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameChunkOldPalettePacket {
    pub skip_entries: AsepriteByte,
    pub color_count: AsepriteByte,
    pub colors: Vec<AsepritePaletteColor>,
    pub actual_color_count: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameChunkColorProfileICCProfile {
    pub size: AsepriteDword,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AsepriteCelData {
    Raw {
        width: AsepriteWord,
        height: AsepriteWord,
        pixel_data: Vec<u8>,
    },
    LinkedCel {
        frame_position: AsepriteWord,
    },
    CompressedImage {
        width: AsepriteWord,
        height: AsepriteWord,
        pixel_data: Vec<u8>,
    },
    CompressedTilemap {
        width: AsepriteWord,
        height: AsepriteWord,
        bits_per_tile: AsepriteWord,
        tile_id_bitmask: AsepriteDword,
        x_flip_bitmask: AsepriteDword,
        y_flip_bitmask: AsepriteDword,
        diagonal_flip_bitmask: AsepriteDword,
        reserved: [u8; 10],
        tile_data: Vec<u8>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameChunkPaletteEntry {
    pub flags: FlagsWord,
    pub red: AsepriteByte,
    pub green: AsepriteByte,
    pub blue: AsepriteByte,
    pub alpha: AsepriteByte,
    pub color_name: Option<AsepriteString>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AsepriteFrameChunkData {
    OldPalette {
        packet_count: AsepriteWord,
        packets: Vec<AsepriteFrameChunkOldPalettePacket>,
    },
    Layer {
        flags: FlagsWord,
        layer_type: AsepriteWord,
        child_level: AsepriteWord,
        default_width_ignored: AsepriteWord,
        default_height_ignored: AsepriteWord,
        blend_mode: AsepriteWord,
        opacity: AsepriteByte,
        zero_reserved: [u8; 3],
        name: AsepriteString,
        tileset_index: Option<AsepriteDword>,
        uuid: Option<AsepriteUUID>,
    },
    Cel {
        layer_index: AsepriteWord,
        x: AsepriteShort,
        y: AsepriteShort,
        opacity_level: AsepriteByte,
        cel_type: AsepriteWord,
        z_index: AsepriteShort,
        zero_reserved: [u8; 5],
        data: AsepriteCelData,
    },
    ColorProfile {
        profile_type: AsepriteWord,
        flags: FlagsWord,
        gamma: AsepriteFixed,
        zero_reserved: [u8; 8],
        icc_profile: Option<AsepriteFrameChunkColorProfileICCProfile>,
    },
    Palette {
        palette_size_total: AsepriteDword,
        color_index_first: AsepriteDword,
        color_index_last: AsepriteDword,
        zero_reserved: [u8; 8],
        actual_entry_count: usize,
        entries: Vec<AsepriteFrameChunkPaletteEntry>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrameChunk {
    pub header: AsepriteFrameChunkHeader,
    pub data: AsepriteFrameChunkData,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFrame {
    pub header: AsepriteFrameHeader,
    pub chunks: Vec<AsepriteFrameChunk>,
    pub actual_chunk_count: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AsepriteFile {
    pub header: AsepriteHeader,
    pub frames: Vec<AsepriteFrame>,
}

impl<'reader, R: Read> AsepriteParser<'reader, R> {
    pub fn from_reader(reader: &'reader mut R) -> Self {
        Self {
            reader,
            layer_has_uuid: false,
            pixel_format: PixelFormat::Unknown,
            bytes_read: 0,
        }
    }

    pub fn read_array<const N: usize>(&mut self) -> anyhow::Result<[u8; N]> {
        let mut buf = [0; N];

        self.reader
            .read_exact(&mut buf)
            .with_context(|| format!("failed to read {N} raw bytes into array"))?;

        self.bytes_read += N;

        Ok(buf)
    }

    pub fn read_vec(&mut self, size: usize) -> anyhow::Result<Vec<u8>> {
        let mut buf = Vec::new();

        buf.try_reserve_exact(size)
            .with_context(|| format!("failed to reserve {size} bytes in Vec"))?;

        buf.resize(size, 0);

        self.reader
            .read_exact(&mut buf)
            .with_context(|| format!("failed to read {size} raw bytes into Vec"))?;

        self.bytes_read += size;

        Ok(buf)
    }

    pub fn read_byte(&mut self) -> anyhow::Result<AsepriteByte> {
        Ok(u8::from_le_bytes(
            self.read_array().context("failed to read Aseprite BYTE")?,
        ))
    }

    pub fn read_word(&mut self) -> anyhow::Result<AsepriteWord> {
        Ok(u16::from_le_bytes(
            self.read_array().context("failed to read Aseprite WORD")?,
        ))
    }

    pub fn read_short(&mut self) -> anyhow::Result<AsepriteShort> {
        Ok(i16::from_le_bytes(
            self.read_array().context("failed to read Aseprite SHORT")?,
        ))
    }

    pub fn read_dword(&mut self) -> anyhow::Result<AsepriteDword> {
        Ok(u32::from_le_bytes(
            self.read_array().context("failed to read Aseprite DWORD")?,
        ))
    }

    pub fn read_long(&mut self) -> anyhow::Result<AsepriteLong> {
        Ok(i32::from_le_bytes(
            self.read_array().context("failed to read Aseprite LONG")?,
        ))
    }

    pub fn read_fixed(&mut self) -> anyhow::Result<AsepriteFixed> {
        Ok(AsepriteFixed {
            integer: self
                .read_word()
                .context("failed to read Aseprite FIXED's integer part")?,
            fractional: self
                .read_word()
                .context("failed to read Aseprite FIXED's fractional part")?,
        })
    }

    pub fn read_float(&mut self) -> anyhow::Result<AsepriteFloat> {
        Ok(f32::from_le_bytes(
            self.read_array().context("failed to read Aseprite FLOAT")?,
        ))
    }

    pub fn read_double(&mut self) -> anyhow::Result<AsepriteDouble> {
        Ok(f64::from_le_bytes(
            self.read_array()
                .context("failed to read Aseprite DOUBLE")?,
        ))
    }

    pub fn read_qword(&mut self) -> anyhow::Result<AsepriteQword> {
        Ok(u64::from_le_bytes(
            self.read_array().context("failed to read Aseprite QWORD")?,
        ))
    }

    pub fn read_long64(&mut self) -> anyhow::Result<AsepriteLong64> {
        Ok(i64::from_le_bytes(
            self.read_array()
                .context("failed to read Aseprite LONG64")?,
        ))
    }

    pub fn read_string(&mut self) -> anyhow::Result<AsepriteString> {
        let length = self
            .read_word()
            .context("failed to read Aseprite STRING's length")?;

        let characters = self
            .read_vec(length as usize)
            .context("failed to read Aseprite STRING's character bytes")?;

        let actual_string = String::from_utf8(characters.clone())
            .context("failed to convert Aseprite STRING to UTF-8 String")?;

        Ok(AsepriteString {
            length,
            characters,
            actual_string,
        })
    }

    pub fn read_point(&mut self) -> anyhow::Result<AsepritePoint> {
        Ok(AsepritePoint {
            x: self
                .read_long()
                .context("failed to read Aseprite POINT's X coordinate")?,
            y: self
                .read_long()
                .context("failed to read Aseprite POINT's Y coordinate")?,
        })
    }

    pub fn read_size(&mut self) -> anyhow::Result<AsepriteSize> {
        Ok(AsepriteSize {
            width: self
                .read_long()
                .context("failed to read Aseprite SIZE's width")?,
            height: self
                .read_long()
                .context("failed to read Aseprite SIZE's height")?,
        })
    }

    pub fn read_rect(&mut self) -> anyhow::Result<AsepriteRect> {
        Ok(AsepriteRect {
            origin: self
                .read_point()
                .context("failed to read Aseprite RECT's origin")?,
            size: self
                .read_size()
                .context("failed to read Aseprite RECT's size")?,
        })
    }

    pub fn read_uuid(&mut self) -> anyhow::Result<AsepriteUUID> {
        Ok(AsepriteUUID(
            self.read_array().context("failed to read Aseprite UUID")?,
        ))
    }

    pub fn read_header(&mut self) -> anyhow::Result<AsepriteHeader> {
        Ok(AsepriteHeader {
            file_size: self
                .read_dword()
                .context("failed to read Aseprite header's file size")?,
            magic: self
                .read_word()
                .context("failed to read Aseprite header's magic number")?,
            frame_count: self
                .read_word()
                .context("failed to read Aseprite header's frame count")?,
            width: self
                .read_word()
                .context("failed to read Aseprite header's width")?,
            height: self
                .read_word()
                .context("failed to read Aseprite header's height")?,
            color_depth: self
                .read_word()
                .context("failed to read Aseprite header's color depth")?,
            flags: FlagsDword(
                self.read_dword()
                    .context("failed to read Aseprite header's flags")?,
            ),
            speed_ms_deprecated: self
                .read_word()
                .context("failed to read Aseprite header's speed")?,
            zero_dword1: self
                .read_dword()
                .context("failed to read Aseprite header's zeroed DWORD #1")?,
            zero_dword2: self
                .read_dword()
                .context("failed to read Aseprite header's zeroed DWORD #2")?,
            palette_entry: self
                .read_byte()
                .context("failed to read Aseprite header's palette entry (index)")?,
            ignored_bytes: self
                .read_array()
                .context("failed to read Aseprite header's ignored BYTE[3] bytes")?,
            color_count: self
                .read_word()
                .context("failed to read Aseprite header's number of colors")?,
            pixel_width: self
                .read_byte()
                .context("failed to read Aseprite header's pixel width")?,
            pixel_height: self
                .read_byte()
                .context("failed to read Aseprite header's pixel height")?,
            grid_x: self
                .read_short()
                .context("failed to read Aseprite header's grid X position")?,
            grid_y: self
                .read_short()
                .context("failed to read Aseprite header's grid Y position")?,
            grid_width: self
                .read_word()
                .context("failed to read Aseprite header's grid width")?,
            grid_height: self
                .read_word()
                .context("failed to read Aseprite header's grid height")?,
            zero_reserved: self
                .read_array()
                .context("failed to read Aseprite header's zero reserved trailing bytes")?,
        })
    }

    pub fn read_frame_header(&mut self) -> anyhow::Result<AsepriteFrameHeader> {
        Ok(AsepriteFrameHeader {
            size_bytes: self
                .read_dword()
                .context("failed to read Aseprite frame header's size")?,
            magic: self
                .read_word()
                .context("failed to read Aseprite frame header's magic")?,
            chunk_count_old: self
                .read_word()
                .context("failed to read Aseprite frame header's old chunk count")?,
            duration_milliseconds: self
                .read_word()
                .context("failed to read Aseprite frame header's duration")?,
            zero_reserved: self
                .read_array()
                .context("failed to read Aseprite frame header's zero reserved BYTE[2]")?,
            chunk_count_new: self
                .read_dword()
                .context("failed to read Aseprite frame header's new chunk count")?,
        })
    }

    pub fn read_palette_color(&mut self) -> anyhow::Result<AsepritePaletteColor> {
        Ok(AsepritePaletteColor {
            red: self
                .read_byte()
                .context("failed to read Aseprite palette red color")?,
            green: self
                .read_byte()
                .context("failed to read Aseprite palette green color")?,
            blue: self
                .read_byte()
                .context("failed to read Aseprite palette blue color")?,
        })
    }

    pub fn read_old_palette_packet(
        &mut self,
    ) -> anyhow::Result<AsepriteFrameChunkOldPalettePacket> {
        let skip_entries = self
            .read_byte()
            .context("failed to read Aseprite old palette chunk packet's skip entries")?;

        let color_count = self
            .read_byte()
            .context("failed to read Aseprite old palette chunk packet's color count")?;

        let actual_color_count = if color_count == 0 {
            256
        } else {
            color_count as usize
        };

        let mut colors = Vec::with_capacity(actual_color_count);

        for color_num in 0..actual_color_count {
            let color = self.read_palette_color().with_context(|| {
                format!("failed to read Aseprite old palette chunk packet's color #{color_num}")
            })?;

            colors.push(color);
        }

        Ok(AsepriteFrameChunkOldPalettePacket {
            skip_entries,
            color_count,
            colors,
            actual_color_count,
        })
    }

    pub fn read_chunk_header(&mut self) -> anyhow::Result<AsepriteFrameChunkHeader> {
        Ok(AsepriteFrameChunkHeader {
            size: self
                .read_dword()
                .context("failed to read Aseprite chunk header's size")?,
            chunk_type: self
                .read_word()
                .context("failed to read Aseprite chunk header's chunk type")?,
        })
    }

    pub fn read_color_profile_icc_profile(
        &mut self,
    ) -> anyhow::Result<AsepriteFrameChunkColorProfileICCProfile> {
        let size = self
            .read_dword()
            .context("failed to read Aseprite color chunk ICC profile's size")?;

        let data = self
            .read_vec(size as usize)
            .context("failed to read Aseprite color chunk ICC profile's data")?;

        Ok(AsepriteFrameChunkColorProfileICCProfile { size, data })
    }

    pub fn read_chunk_old_palette(&mut self) -> anyhow::Result<AsepriteFrameChunkData> {
        let packet_count = self
            .read_word()
            .context("failed to read Aseprite old palette chunk's packet count")?;

        let actual_packet_count = packet_count as usize;

        let mut packets = Vec::with_capacity(actual_packet_count);

        for packet_num in 0..actual_packet_count {
            let packet = self.read_old_palette_packet().with_context(|| {
                format!("failed to read Aseprite old palette chunk's packet #{packet_num}")
            })?;

            packets.push(packet);
        }

        Ok(AsepriteFrameChunkData::OldPalette {
            packet_count,
            packets,
        })
    }

    pub fn read_chunk_layer(&mut self) -> anyhow::Result<AsepriteFrameChunkData> {
        let flags = self
            .read_word()
            .context("failed to read Aseprite layer chunk's flags")?;

        let layer_type = self
            .read_word()
            .context("failed to read Aseprite layer chunk's layer type")?;

        let child_level = self
            .read_word()
            .context("failed to read Aseprite layer chunk's child level")?;

        let default_width_ignored = self
            .read_word()
            .context("failed to read Aseprite layer chunk's default layer width")?;

        let default_height_ignored = self
            .read_word()
            .context("failed to read Aseprite layer chunk's default layer height")?;

        let blend_mode = self
            .read_word()
            .context("failed to read Aseprite layer chunk's blend mode")?;

        let opacity = self
            .read_byte()
            .context("failed to read Aseprite layer chunk's opacity")?;

        let zero_reserved = self
            .read_array()
            .context("failed to read Aseprite layer chunk's zero reserved BYTE[3]")?;

        let name = self
            .read_string()
            .context("failed to read Aseprite layer chunk's name")?;

        let tileset_index = if layer_type == ASEPRITE_LAYER_TYPE_TILEMAP {
            Some(
                self.read_dword()
                    .context("failed to read Aseprite layer chunk's tileset index")?,
            )
        } else {
            None
        };

        let uuid = if self.layer_has_uuid {
            Some(
                self.read_uuid()
                    .context("failed to read Aseprite layer chunk's layer UUID")?,
            )
        } else {
            None
        };

        Ok(AsepriteFrameChunkData::Layer {
            flags: FlagsWord(flags),
            layer_type,
            child_level,
            default_width_ignored,
            default_height_ignored,
            blend_mode,
            opacity,
            zero_reserved,
            name,
            tileset_index,
            uuid,
        })
    }

    pub fn read_chunk_color_profile(&mut self) -> anyhow::Result<AsepriteFrameChunkData> {
        let profile_type = self
            .read_word()
            .context("failed to read Aseprite color profile chunk's profile type")?;

        let flags = self
            .read_word()
            .context("failed to read Aseprite color profile chunk's flags")?;

        let gamma = self
            .read_fixed()
            .context("failed to read Aseprite color profile chunk's gamma")?;

        let zero_reserved = self
            .read_array()
            .context("failed to read Aseprite color profile chunk's zero reserved BYTE[8]")?;

        let icc_profile = if profile_type == ASEPRITE_COLOR_PROFILE_TYPE_ICC {
            Some(
                self.read_color_profile_icc_profile()
                    .context("failed to read Aseprite color profile chunks's ICC profile")?,
            )
        } else {
            None
        };

        Ok(AsepriteFrameChunkData::ColorProfile {
            profile_type,
            flags: FlagsWord(flags),
            gamma,
            zero_reserved,
            icc_profile,
        })
    }

    pub fn read_chunk_cel(
        &mut self,
        full_chunk_size: usize,
    ) -> anyhow::Result<AsepriteFrameChunkData> {
        let layer_index = self
            .read_word()
            .context("failed to read Aseprite cel chunk's layer index")?;

        let x = self
            .read_short()
            .context("failed to read Aseprite cel chunk's X position")?;

        let y = self
            .read_short()
            .context("failed to read Aseprite cel chunk's Y position")?;

        let opacity_level = self
            .read_byte()
            .context("failed to read Aseprite cel chunk's opacity level")?;

        let cel_type = self
            .read_word()
            .context("failed to read Aseprite cel chunk's cel type")?;

        let z_index = self
            .read_short()
            .context("failed to read Aseprite cel chunk's Z-Index")?;

        let zero_reserved = self
            .read_array()
            .context("failed to read Aseprite cel chunk's zero reserved BYTE[5]")?;

        const CHUNK_WITHOUT_RAW: usize = 26;
        const CHUNK_WITHOUT_COMP_DATA: usize = 26;
        const CHUNK_WITHOUT_COMP_TILEMAP: usize = 54;

        let data = match cel_type {
            ASEPRITE_CEL_TYPE_RAW => AsepriteCelData::Raw {
                width: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's raw image width")?,
                height: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's raw image height")?,
                pixel_data: self
                    .read_vec(full_chunk_size - CHUNK_WITHOUT_RAW)
                    .context("failed to read Aseprite cel chunk's raw image pixel data")?,
            },
            ASEPRITE_CEL_TYPE_LINKED_CEL => AsepriteCelData::LinkedCel {
                frame_position: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's linked cel frame position")?,
            },
            ASEPRITE_CEL_TYPE_COMPRESSED_IMAGE => AsepriteCelData::CompressedImage {
                width: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's compressed image width")?,
                height: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's compressed image height")?,
                pixel_data: self
                    .read_vec(full_chunk_size - CHUNK_WITHOUT_COMP_DATA)
                    .context("failed to read Aseprite cel chunk's compressed image pixel data")?,
            },
            ASEPRITE_CEL_TYPE_COMPRESSED_TILEMAP => AsepriteCelData::CompressedTilemap {
                width: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's compressed tilemap width")?,
                height: self
                    .read_word()
                    .context("failed to read Aseprite cel chunk's compressed tilemap height")?,
                bits_per_tile: self.read_word().context(
                    "failed to read Aseprite cel chunk's compressed tilemap bits per tile",
                )?,
                tile_id_bitmask: self.read_dword().context(
                    "failed to read Aseprite cel chunk's compressed tilemap tile ID bitmask",
                )?,
                x_flip_bitmask: self.read_dword().context(
                    "failed to read Aseprite cel chunk's compressed tilemap X flip bitmask",
                )?,
                y_flip_bitmask: self.read_dword().context(
                    "failed to read Aseprite cel chunk's compressed tilemap Y flip bitmask",
                )?,
                diagonal_flip_bitmask: self.read_dword().context(
                    "failed to read Aseprite cel chunk's compressed tilemap diagonal flip bitmask",
                )?,
                reserved: self.read_array().context(
                    "failed to read Aseprite cel chunk's compressed tilemap reserved BYTE[10]",
                )?,
                tile_data: self
                    .read_vec(full_chunk_size - CHUNK_WITHOUT_COMP_TILEMAP)
                    .context("failed to read Aseprite cel chunk's compressed tilemap tile data")?,
            },
            unknown => {
                anyhow::bail!("unknown cel type {unknown} in Aseprite cel chunk")
            }
        };

        Ok(AsepriteFrameChunkData::Cel {
            layer_index,
            x,
            y,
            opacity_level,
            cel_type,
            z_index,
            zero_reserved,
            data,
        })
    }

    pub fn read_palette_entry(&mut self) -> anyhow::Result<AsepriteFrameChunkPaletteEntry> {
        let flags = FlagsWord(
            self.read_word()
                .context("failed to read Aseprite palette chunk entry's flags")?,
        );

        let red = self
            .read_byte()
            .context("failed to read Aseprite palette chunk entry's red channel"
                    )?;

        let green = self
            .read_byte()
            .context("failed to read Aseprite palette chunk entry's green channel")?;

        let blue = self
            .read_byte()
            .context("failed to read Aseprite palette chunk entry's blue channel")?;

        let alpha = self
            .read_byte()
            .context("failed to read Aseprite palette chunk entry's alpha channel")?;

        let color_name = if flags.contains(ASEPRITE_PALETTE_ENTRY_FLAG_HAS_NAME) {
            Some(
                self.read_string()
                    .context("failed to read Aseprite palette chunk entry's name")?,
            )
        } else {
            None
        };

        Ok(AsepriteFrameChunkPaletteEntry {
            flags,
            red,
            green,
            blue,
            alpha,
            color_name,
        })
    }

    pub fn read_chunk_palette(&mut self) -> anyhow::Result<AsepriteFrameChunkData> {
        let palette_size_total = self
            .read_dword()
            .context("failed to read Aseprite palette chunk's total palette size")?;

        let color_index_first = self
            .read_dword()
            .context("failed to read Aseprite palette chunk's first color index to change")?;

        let color_index_last = self
            .read_dword()
            .context("failed to read Aseprite palette chunk's last color index to change")?;

        let zero_reserved = self
            .read_array()
            .context("failed to read Aseprite palette chunk's zero reserved BYTE[8]")?;

        let actual_entry_count = (color_index_last + 1 - color_index_first) as usize;

        let mut entries = Vec::with_capacity(actual_entry_count);

        for entry_num in 0..actual_entry_count {
            let entry = self.read_palette_entry().with_context(|| {
                format!("failed to read Aseprite palette chunk's entry #{entry_num}")
            })?;

            entries.push(entry);
        }

        Ok(AsepriteFrameChunkData::Palette {
            palette_size_total,
            color_index_first,
            color_index_last,
            zero_reserved,
            entries,
            actual_entry_count,
        })
    }

    pub fn read_chunk(&mut self) -> anyhow::Result<AsepriteFrameChunk> {
        let header = self
            .read_chunk_header()
            .context("failed to read Aseprite chunk header")?;

        let data = match header.chunk_type {
            ASEPRITE_CHUNK_COLOR_PROFILE => self
                .read_chunk_color_profile()
                .context("failed to read Aseprite color profile chunk")?,
            ASEPRITE_CHUNK_OLD_PALETTE => self
                .read_chunk_old_palette()
                .context("failed to read Aseprite old palette chunk")?,
            ASEPRITE_CHUNK_LAYER => self
                .read_chunk_layer()
                .context("failed to read Aseprite layer chunk")?,
            ASEPRITE_CHUNK_CEL => self
                .read_chunk_cel(header.size as usize)
                .context("failed to read Aseprite cel chunk")?,
            ASEPRITE_CHUNK_PALETTE => self
                .read_chunk_palette()
                .context("failed to read Aseprite palette chunk")?,
            unknown => {
                anyhow::bail!("unknown Aseprite chunk type {unknown:#06x}")
            }
        };

        Ok(AsepriteFrameChunk { header, data })
    }

    pub fn read_frame(&mut self) -> anyhow::Result<AsepriteFrame> {
        let header = self
            .read_frame_header()
            .context("failed to read Aseprite frame header")?;

        let actual_chunk_count = if header.chunk_count_new != 0 {
            header.chunk_count_new as usize
        } else {
            header.chunk_count_old as usize
        };

        let mut chunks = Vec::with_capacity(actual_chunk_count);

        for frame_chunk_num in 0..actual_chunk_count {
            let frame_chunk = self.read_chunk().with_context(|| {
                format!("failed to read Aseprite frame chunk #{frame_chunk_num}")
            })?;

            chunks.push(frame_chunk);
        }

        Ok(AsepriteFrame {
            header,
            chunks,
            actual_chunk_count,
        })
    }

    pub fn read_file(&mut self) -> anyhow::Result<AsepriteFile> {
        let header = self
            .read_header()
            .context("failed to read Aseprite header")?;

        self.pixel_format = match header.color_depth {
            ASEPRITE_HEADER_COLOR_DEPTH_RGBA => PixelFormat::Rgba,
            ASEPRITE_HEADER_COLOR_DEPTH_GRAYSCALE => PixelFormat::Grayscale,
            ASEPRITE_HEADER_COLOR_DEPTH_INDEXED => PixelFormat::Indexed,
            unknown => {
                anyhow::bail!("unknown color depth {unknown} in Aseprite file header")
            }
        };

        self.layer_has_uuid = header.flags.contains(ASEPRITE_HEADER_FLAG_LAYER_HAS_UUID);

        let frame_count = header.frame_count as usize;

        let mut frames = Vec::with_capacity(frame_count);

        for frame_num in 0..frame_count {
            let frame = self
                .read_frame()
                .with_context(|| format!("failed to read Aseprite frame #{frame_num}"))?;

            frames.push(frame);
        }

        Ok(AsepriteFile { header, frames })
    }
}

pub fn read_file<P: AsRef<Path>>(path: P) -> anyhow::Result<AsepriteFile> {
    let file =
        File::open(&path).with_context(|| format!("failed to open file {:?}", path.as_ref()))?;

    let mut reader = BufReader::new(file);

    let mut parser = AsepriteParser::from_reader(&mut reader);

    parser
        .read_file()
        .with_context(|| format!("failed to read Aseprite file {:?}", path.as_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::ops::Range;

    const TEST0: [u8; 0x30C] = [
        0x0C, 0x03, 0x00, 0x00, 0xE0, 0xA5, 0x01, 0x00, 0x40, 0x00, 0x2A, 0x00, 0x20, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x80, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8C, 0x02, 0x00, 0x00, 0xFA, 0xF1, 0x04,
        0x00, 0x64, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x16, 0x00, 0x00, 0x00, 0x07, 0x20,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x8A, 0x01, 0x00, 0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x80, 0x05, 0x04, 0x03, 0x0E,
        0x0C, 0x0C, 0x2D, 0x1B, 0x1E, 0x61, 0x27, 0x21, 0xB9, 0x45, 0x1D, 0xF1, 0x64, 0x1F, 0xFC,
        0xA5, 0x70, 0xFF, 0xE0, 0xB7, 0xFF, 0xFF, 0xFF, 0xFF, 0xF0, 0x89, 0xF8, 0xC5, 0x3A, 0xE8,
        0x8A, 0x36, 0xB0, 0x5B, 0x2C, 0x67, 0x39, 0x31, 0x27, 0x1F, 0x1B, 0x4C, 0x3D, 0x2E, 0x85,
        0x5F, 0x39, 0xD3, 0x97, 0x41, 0xF8, 0xF6, 0x44, 0xD5, 0xDC, 0x1D, 0xAD, 0xB8, 0x34, 0x7F,
        0x8E, 0x44, 0x58, 0x63, 0x35, 0x33, 0x3C, 0x24, 0x18, 0x1C, 0x19, 0x29, 0x3F, 0x21, 0x47,
        0x72, 0x38, 0x61, 0xA5, 0x3F, 0x8F, 0xD0, 0x32, 0xC4, 0xF1, 0x29, 0xD0, 0xFF, 0xEA, 0x97,
        0xED, 0xCA, 0x59, 0xCF, 0x93, 0x42, 0xA4, 0x59, 0x3D, 0x6F, 0x43, 0x27, 0x41, 0x2D, 0x14,
        0x12, 0x1D, 0x1B, 0x24, 0x47, 0x2B, 0x4E, 0x95, 0x27, 0x89, 0xCD, 0x42, 0xBF, 0xE8, 0x73,
        0xEF, 0xE8, 0xF1, 0xF2, 0xFF, 0xC9, 0xD4, 0xFD, 0x8A, 0xA1, 0xF6, 0x45, 0x72, 0xE3, 0x49,
        0x41, 0x82, 0x78, 0x64, 0xC6, 0x9C, 0x8B, 0xDB, 0xCE, 0xAA, 0xED, 0xFA, 0xD6, 0xFF, 0xEE,
        0xB5, 0x9C, 0xD4, 0x80, 0xBB, 0x90, 0x52, 0xBC, 0x17, 0x15, 0x16, 0x37, 0x33, 0x34, 0x69,
        0x5B, 0x59, 0xB2, 0x8B, 0x78, 0xE2, 0xB2, 0x7E, 0xF6, 0xD8, 0x96, 0xFC, 0xF7, 0xBE, 0xEC,
        0xEB, 0xE7, 0xCB, 0xC6, 0xC1, 0xA6, 0x9E, 0x9A, 0x80, 0x7B, 0x7A, 0x59, 0x57, 0x57, 0x32,
        0x32, 0x32, 0x4F, 0x34, 0x2F, 0x8C, 0x5B, 0x3E, 0xC6, 0x85, 0x56, 0xD6, 0xA8, 0x51, 0xB4,
        0x75, 0x38, 0x72, 0x4B, 0x2C, 0x45, 0x2A, 0x1B, 0x61, 0x68, 0x3A, 0x93, 0x94, 0x46, 0xC6,
        0xB8, 0x58, 0xEF, 0xDD, 0x91, 0xB5, 0xE7, 0xCB, 0x86, 0xC6, 0x9A, 0x5D, 0x9B, 0x79, 0x48,
        0x68, 0x59, 0x2C, 0x3B, 0x39, 0x17, 0x18, 0x19, 0x2C, 0x34, 0x38, 0x46, 0x54, 0x56, 0x64,
        0x87, 0x8C, 0x8A, 0xC4, 0xC3, 0xAF, 0xE9, 0xDF, 0xDC, 0xEA, 0xEE, 0xB8, 0xCC, 0xD8, 0x88,
        0xA3, 0xBC, 0x5E, 0x71, 0x8E, 0x48, 0x52, 0x62, 0x28, 0x2C, 0x3C, 0x46, 0x47, 0x62, 0x69,
        0x66, 0x82, 0x9A, 0x97, 0xB9, 0xC5, 0xC7, 0xDD, 0xE6, 0xE7, 0xF0, 0xEE, 0xE6, 0xEA, 0xE3,
        0xCD, 0xDF, 0xBF, 0xA5, 0xC9, 0x87, 0x73, 0x8F, 0x56, 0x4F, 0x5B, 0x32, 0x2F, 0x35, 0x36,
        0x28, 0x2B, 0x65, 0x49, 0x56, 0x96, 0x68, 0x88, 0xC0, 0x90, 0xA9, 0xD4, 0xB8, 0xB8, 0xEA,
        0xE0, 0xDD, 0xF1, 0xEB, 0xDB, 0xDD, 0xCE, 0xBF, 0xBD, 0xA4, 0x99, 0x88, 0x6E, 0x6A, 0x59,
        0x4D, 0x4D, 0x33, 0x27, 0x2A, 0xB2, 0x94, 0x76, 0xE1, 0xBF, 0x89, 0xF8, 0xE3, 0x98, 0xFF,
        0xE9, 0xE3, 0xFD, 0xC9, 0xC9, 0xF6, 0xA2, 0xA8, 0xE2, 0x72, 0x85, 0xB2, 0x52, 0x66, 0x64,
        0x36, 0x4B, 0x2A, 0x1E, 0x23, 0x1F, 0x00, 0x00, 0x00, 0x04, 0x20, 0x03, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x07, 0x00, 0x4C,
        0x61, 0x79, 0x65, 0x72, 0x20, 0x31, 0xBD, 0x00, 0x00, 0x00, 0x05, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xFF, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00,
        0x2A, 0x00, 0x78, 0x9C, 0xED, 0xDA, 0xC1, 0x09, 0x80, 0x30, 0x0C, 0x85, 0x61, 0x41, 0x1D,
        0x52, 0x9C, 0xC0, 0x0D, 0x3C, 0xB9, 0x80, 0xDB, 0x74, 0x24, 0x17, 0xA9, 0x44, 0x08, 0xE4,
        0xA0, 0x9E, 0xC4, 0x07, 0xCD, 0x5F, 0x78, 0xF4, 0x9A, 0xAF, 0x69, 0x4F, 0x4D, 0xD7, 0x3D,
        0xAF, 0x71, 0xE8, 0x6B, 0xCB, 0x79, 0xA1, 0x5F, 0xF6, 0xB2, 0xAF, 0xF5, 0x28, 0x5B, 0x93,
        0x31, 0xDB, 0xD3, 0x19, 0xB4, 0x6E, 0xF7, 0xDC, 0xF9, 0xB3, 0xD8, 0xA3, 0x3F, 0xBE, 0x89,
        0x2C, 0x76, 0xF7, 0x5B, 0x96, 0x79, 0xBA, 0xDC, 0xD9, 0x92, 0xB1, 0xE7, 0x9E, 0xE8, 0x57,
        0xD7, 0xA2, 0xBE, 0xFF, 0xEA, 0x3A, 0xF0, 0xE3, 0xC7, 0x8F, 0x1F, 0x3F, 0x7E, 0xFC, 0xF8,
        0xF1, 0xE3, 0xC7, 0x8F, 0x1F, 0x3F, 0x7E, 0xFC, 0xF8, 0xF1, 0xE3, 0xC7, 0x8F, 0x1F, 0x3F,
        0x7E, 0xFC, 0xF8, 0xF1, 0xE3, 0xC7, 0x8F, 0xFF, 0x4B, 0x7F, 0xC6, 0x3F, 0xF0, 0xE8, 0xB7,
        0x19, 0x08, 0x75, 0x3D, 0x2A, 0xBF, 0xF5, 0x3E, 0xB3, 0xDF, 0xE7, 0x5F, 0x7C, 0x57, 0xD7,
        0xF5, 0x47, 0xE2, 0xFC, 0x9B, 0x7A, 0x0E, 0x51, 0x15, 0xB3, 0x9F, 0xD2, 0xDF, 0x30, 0x8B,
    ];

    const TEST0_HEADER_RANGE: Range<usize> = 0x000..0x080;
    const TEST0_FRAME0_HEADER: Range<usize> = 0x080..0x090;
    const TEST0_FRAME0_CHUNK0_HEADER: Range<usize> = 0x090..0x096;
    const TEST0_FRAME0_CHUNK0_DATA_COLOR_PROFILE: Range<usize> = 0x096..0x0A6;
    const TEST0_FRAME0_CHUNK0: Range<usize> = 0x090..0x0A6;
    const TEST0_FRAME0_CHUNK1: Range<usize> = 0x0A6..0x230;
    const TEST0_FRAME0_CHUNK2: Range<usize> = 0x230..0x24F;
    const TEST0_FRAME0_CHUNK3: Range<usize> = 0x24F..0x30C;
    // const TEST_FRAME0: Range<usize> = 0x080..0x30C;

    #[test]
    fn parse_header_with_flags_and_pixel_format() {
        let mut reader = Cursor::new([
            0xF0, 0x12, 0x00, 0x00, 0xE0, 0xA5, 0x01, 0x00, 0x4C, 0x00, 0x4C, 0x00, 0x20, 0x00,
            0x05, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x80, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
            0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        if ps.read_file().is_ok() {
            panic!("read_file() returned Ok for a short file");
        }

        assert_eq!(ps.bytes_read, 128);
        assert!(ps.layer_has_uuid);
        assert_eq!(ps.pixel_format, PixelFormat::Rgba)
    }

    #[test]
    fn parse_header() {
        let mut reader = Cursor::new(&TEST0[TEST0_HEADER_RANGE]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let header = ps.read_header().unwrap();

        assert_eq!(ps.bytes_read, 128);
        assert_eq!(
            header,
            AsepriteHeader {
                file_size: (780),
                magic: (0xA5E0),
                frame_count: (1),
                width: (64),
                height: (42),
                color_depth: (32),
                flags: FlagsDword(1),
                speed_ms_deprecated: (100),
                zero_dword1: (0),
                zero_dword2: (0),
                palette_entry: (0),
                ignored_bytes: [0; 3],
                color_count: (128),
                pixel_width: (1),
                pixel_height: (1),
                grid_x: (0),
                grid_y: (0),
                grid_width: (16),
                grid_height: (16),
                zero_reserved: [0; 84],
            }
        );
    }

    #[test]
    fn parse_frame0_header() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_HEADER]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let frame_header = ps.read_frame_header().unwrap();

        assert_eq!(ps.bytes_read, 16);
        assert_eq!(
            frame_header,
            AsepriteFrameHeader {
                size_bytes: (652),
                magic: (0xF1FA),
                chunk_count_old: (4),
                duration_milliseconds: (100),
                zero_reserved: [0; 2],
                chunk_count_new: (4),
            }
        )
    }

    #[test]
    fn parse_frame0_chunk0_header() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK0_HEADER]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk_header = ps.read_chunk_header().unwrap();

        assert_eq!(ps.bytes_read, 6);
        assert_eq!(
            chunk_header,
            AsepriteFrameChunkHeader {
                size: (22),
                chunk_type: ASEPRITE_CHUNK_COLOR_PROFILE,
            }
        );
    }

    #[test]
    fn parse_frame0_chunk0_data_color_profile() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK0_DATA_COLOR_PROFILE]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk_data = ps.read_chunk_color_profile().unwrap();

        assert_eq!(ps.bytes_read, 16);
        assert_eq!(
            chunk_data,
            AsepriteFrameChunkData::ColorProfile {
                profile_type: ASEPRITE_COLOR_PROFILE_TYPE_SRGB,
                flags: FlagsWord(0),
                gamma: AsepriteFixed {
                    integer: (0),
                    fractional: (0)
                },
                zero_reserved: [0; 8],
                icc_profile: None,
            }
        )
    }

    #[test]
    fn parse_frame0_chunk0() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK0]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk = ps.read_chunk().unwrap();

        assert_eq!(ps.bytes_read, 22);
        assert_eq!(
            chunk,
            AsepriteFrameChunk {
                header: AsepriteFrameChunkHeader {
                    size: (22),
                    chunk_type: ASEPRITE_CHUNK_COLOR_PROFILE,
                },
                data: AsepriteFrameChunkData::ColorProfile {
                    profile_type: ASEPRITE_COLOR_PROFILE_TYPE_SRGB,
                    flags: FlagsWord(0),
                    gamma: AsepriteFixed {
                        integer: (0),
                        fractional: (0)
                    },
                    zero_reserved: [0; 8],
                    icc_profile: None,
                }
            }
        )
    }

    #[test]
    fn parse_frame0_chunk1() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK1]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk = ps.read_chunk().unwrap();

        assert_eq!(ps.bytes_read, 394);
        assert_eq!(
            chunk,
            AsepriteFrameChunk {
                header: AsepriteFrameChunkHeader {
                    size: (394),
                    chunk_type: ASEPRITE_CHUNK_OLD_PALETTE,
                },
                data: AsepriteFrameChunkData::OldPalette {
                    packet_count: (1),
                    packets: vec![AsepriteFrameChunkOldPalettePacket {
                        skip_entries: (0),
                        actual_color_count: 128,
                        color_count: (128),
                        colors: vec![
                            AsepritePaletteColor {
                                red: (5),
                                green: (4),
                                blue: (3)
                            },
                            AsepritePaletteColor {
                                red: (14),
                                green: (12),
                                blue: (12)
                            },
                            AsepritePaletteColor {
                                red: (45),
                                green: (27),
                                blue: (30)
                            },
                            AsepritePaletteColor {
                                red: (97),
                                green: (39),
                                blue: (33)
                            },
                            AsepritePaletteColor {
                                red: (185),
                                green: (69),
                                blue: (29)
                            },
                            AsepritePaletteColor {
                                red: (241),
                                green: (100),
                                blue: (31)
                            },
                            AsepritePaletteColor {
                                red: (252),
                                green: (165),
                                blue: (112)
                            },
                            AsepritePaletteColor {
                                red: (255),
                                green: (224),
                                blue: (183)
                            },
                            AsepritePaletteColor {
                                red: (255),
                                green: (255),
                                blue: (255)
                            },
                            AsepritePaletteColor {
                                red: (255),
                                green: (240),
                                blue: (137)
                            },
                            AsepritePaletteColor {
                                red: (248),
                                green: (197),
                                blue: (58)
                            },
                            AsepritePaletteColor {
                                red: (232),
                                green: (138),
                                blue: (54)
                            },
                            AsepritePaletteColor {
                                red: (176),
                                green: (91),
                                blue: (44)
                            },
                            AsepritePaletteColor {
                                red: (103),
                                green: (57),
                                blue: (49)
                            },
                            AsepritePaletteColor {
                                red: (39),
                                green: (31),
                                blue: (27)
                            },
                            AsepritePaletteColor {
                                red: (76),
                                green: (61),
                                blue: (46)
                            },
                            AsepritePaletteColor {
                                red: (133),
                                green: (95),
                                blue: (57)
                            },
                            AsepritePaletteColor {
                                red: (211),
                                green: (151),
                                blue: (65)
                            },
                            AsepritePaletteColor {
                                red: (248),
                                green: (246),
                                blue: (68)
                            },
                            AsepritePaletteColor {
                                red: (213),
                                green: (220),
                                blue: (29)
                            },
                            AsepritePaletteColor {
                                red: (173),
                                green: (184),
                                blue: (52)
                            },
                            AsepritePaletteColor {
                                red: (127),
                                green: (142),
                                blue: (68)
                            },
                            AsepritePaletteColor {
                                red: (88),
                                green: (99),
                                blue: (53)
                            },
                            AsepritePaletteColor {
                                red: (51),
                                green: (60),
                                blue: (36)
                            },
                            AsepritePaletteColor {
                                red: (24),
                                green: (28),
                                blue: (25)
                            },
                            AsepritePaletteColor {
                                red: (41),
                                green: (63),
                                blue: (33)
                            },
                            AsepritePaletteColor {
                                red: (71),
                                green: (114),
                                blue: (56)
                            },
                            AsepritePaletteColor {
                                red: (97),
                                green: (165),
                                blue: (63)
                            },
                            AsepritePaletteColor {
                                red: (143),
                                green: (208),
                                blue: (50)
                            },
                            AsepritePaletteColor {
                                red: (196),
                                green: (241),
                                blue: (41)
                            },
                            AsepritePaletteColor {
                                red: (208),
                                green: (255),
                                blue: (234)
                            },
                            AsepritePaletteColor {
                                red: (151),
                                green: (237),
                                blue: (202)
                            },
                            AsepritePaletteColor {
                                red: (89),
                                green: (207),
                                blue: (147)
                            },
                            AsepritePaletteColor {
                                red: (66),
                                green: (164),
                                blue: (89)
                            },
                            AsepritePaletteColor {
                                red: (61),
                                green: (111),
                                blue: (67)
                            },
                            AsepritePaletteColor {
                                red: (39),
                                green: (65),
                                blue: (45)
                            },
                            AsepritePaletteColor {
                                red: (20),
                                green: (18),
                                blue: (29)
                            },
                            AsepritePaletteColor {
                                red: (27),
                                green: (36),
                                blue: (71)
                            },
                            AsepritePaletteColor {
                                red: (43),
                                green: (78),
                                blue: (149)
                            },
                            AsepritePaletteColor {
                                red: (39),
                                green: (137),
                                blue: (205)
                            },
                            AsepritePaletteColor {
                                red: (66),
                                green: (191),
                                blue: (232)
                            },
                            AsepritePaletteColor {
                                red: (115),
                                green: (239),
                                blue: (232)
                            },
                            AsepritePaletteColor {
                                red: (241),
                                green: (242),
                                blue: (255)
                            },
                            AsepritePaletteColor {
                                red: (201),
                                green: (212),
                                blue: (253)
                            },
                            AsepritePaletteColor {
                                red: (138),
                                green: (161),
                                blue: (246)
                            },
                            AsepritePaletteColor {
                                red: (69),
                                green: (114),
                                blue: (227)
                            },
                            AsepritePaletteColor {
                                red: (73),
                                green: (65),
                                blue: (130)
                            },
                            AsepritePaletteColor {
                                red: (120),
                                green: (100),
                                blue: (198)
                            },
                            AsepritePaletteColor {
                                red: (156),
                                green: (139),
                                blue: (219)
                            },
                            AsepritePaletteColor {
                                red: (206),
                                green: (170),
                                blue: (237)
                            },
                            AsepritePaletteColor {
                                red: (250),
                                green: (214),
                                blue: (255)
                            },
                            AsepritePaletteColor {
                                red: (238),
                                green: (181),
                                blue: (156)
                            },
                            AsepritePaletteColor {
                                red: (212),
                                green: (128),
                                blue: (187)
                            },
                            AsepritePaletteColor {
                                red: (144),
                                green: (82),
                                blue: (188)
                            },
                            AsepritePaletteColor {
                                red: (23),
                                green: (21),
                                blue: (22)
                            },
                            AsepritePaletteColor {
                                red: (55),
                                green: (51),
                                blue: (52)
                            },
                            AsepritePaletteColor {
                                red: (105),
                                green: (91),
                                blue: (89)
                            },
                            AsepritePaletteColor {
                                red: (178),
                                green: (139),
                                blue: (120)
                            },
                            AsepritePaletteColor {
                                red: (226),
                                green: (178),
                                blue: (126)
                            },
                            AsepritePaletteColor {
                                red: (246),
                                green: (216),
                                blue: (150)
                            },
                            AsepritePaletteColor {
                                red: (252),
                                green: (247),
                                blue: (190)
                            },
                            AsepritePaletteColor {
                                red: (236),
                                green: (235),
                                blue: (231)
                            },
                            AsepritePaletteColor {
                                red: (203),
                                green: (198),
                                blue: (193)
                            },
                            AsepritePaletteColor {
                                red: (166),
                                green: (158),
                                blue: (154)
                            },
                            AsepritePaletteColor {
                                red: (128),
                                green: (123),
                                blue: (122)
                            },
                            AsepritePaletteColor {
                                red: (89),
                                green: (87),
                                blue: (87)
                            },
                            AsepritePaletteColor {
                                red: (50),
                                green: (50),
                                blue: (50)
                            },
                            AsepritePaletteColor {
                                red: (79),
                                green: (52),
                                blue: (47)
                            },
                            AsepritePaletteColor {
                                red: (140),
                                green: (91),
                                blue: (62)
                            },
                            AsepritePaletteColor {
                                red: (198),
                                green: (133),
                                blue: (86)
                            },
                            AsepritePaletteColor {
                                red: (214),
                                green: (168),
                                blue: (81)
                            },
                            AsepritePaletteColor {
                                red: (180),
                                green: (117),
                                blue: (56)
                            },
                            AsepritePaletteColor {
                                red: (114),
                                green: (75),
                                blue: (44)
                            },
                            AsepritePaletteColor {
                                red: (69),
                                green: (42),
                                blue: (27)
                            },
                            AsepritePaletteColor {
                                red: (97),
                                green: (104),
                                blue: (58)
                            },
                            AsepritePaletteColor {
                                red: (147),
                                green: (148),
                                blue: (70)
                            },
                            AsepritePaletteColor {
                                red: (198),
                                green: (184),
                                blue: (88)
                            },
                            AsepritePaletteColor {
                                red: (239),
                                green: (221),
                                blue: (145)
                            },
                            AsepritePaletteColor {
                                red: (181),
                                green: (231),
                                blue: (203)
                            },
                            AsepritePaletteColor {
                                red: (134),
                                green: (198),
                                blue: (154)
                            },
                            AsepritePaletteColor {
                                red: (93),
                                green: (155),
                                blue: (121)
                            },
                            AsepritePaletteColor {
                                red: (72),
                                green: (104),
                                blue: (89)
                            },
                            AsepritePaletteColor {
                                red: (44),
                                green: (59),
                                blue: (57)
                            },
                            AsepritePaletteColor {
                                red: (23),
                                green: (24),
                                blue: (25)
                            },
                            AsepritePaletteColor {
                                red: (44),
                                green: (52),
                                blue: (56)
                            },
                            AsepritePaletteColor {
                                red: (70),
                                green: (84),
                                blue: (86)
                            },
                            AsepritePaletteColor {
                                red: (100),
                                green: (135),
                                blue: (140)
                            },
                            AsepritePaletteColor {
                                red: (138),
                                green: (196),
                                blue: (195)
                            },
                            AsepritePaletteColor {
                                red: (175),
                                green: (233),
                                blue: (223)
                            },
                            AsepritePaletteColor {
                                red: (220),
                                green: (234),
                                blue: (238)
                            },
                            AsepritePaletteColor {
                                red: (184),
                                green: (204),
                                blue: (216)
                            },
                            AsepritePaletteColor {
                                red: (136),
                                green: (163),
                                blue: (188)
                            },
                            AsepritePaletteColor {
                                red: (94),
                                green: (113),
                                blue: (142)
                            },
                            AsepritePaletteColor {
                                red: (72),
                                green: (82),
                                blue: (98)
                            },
                            AsepritePaletteColor {
                                red: (40),
                                green: (44),
                                blue: (60)
                            },
                            AsepritePaletteColor {
                                red: (70),
                                green: (71),
                                blue: (98)
                            },
                            AsepritePaletteColor {
                                red: (105),
                                green: (102),
                                blue: (130)
                            },
                            AsepritePaletteColor {
                                red: (154),
                                green: (151),
                                blue: (185)
                            },
                            AsepritePaletteColor {
                                red: (197),
                                green: (199),
                                blue: (221)
                            },
                            AsepritePaletteColor {
                                red: (230),
                                green: (231),
                                blue: (240)
                            },
                            AsepritePaletteColor {
                                red: (238),
                                green: (230),
                                blue: (234)
                            },
                            AsepritePaletteColor {
                                red: (227),
                                green: (205),
                                blue: (223)
                            },
                            AsepritePaletteColor {
                                red: (191),
                                green: (165),
                                blue: (201)
                            },
                            AsepritePaletteColor {
                                red: (135),
                                green: (115),
                                blue: (143)
                            },
                            AsepritePaletteColor {
                                red: (86),
                                green: (79),
                                blue: (91)
                            },
                            AsepritePaletteColor {
                                red: (50),
                                green: (47),
                                blue: (53)
                            },
                            AsepritePaletteColor {
                                red: (54),
                                green: (40),
                                blue: (43)
                            },
                            AsepritePaletteColor {
                                red: (101),
                                green: (73),
                                blue: (86)
                            },
                            AsepritePaletteColor {
                                red: (150),
                                green: (104),
                                blue: (136)
                            },
                            AsepritePaletteColor {
                                red: (192),
                                green: (144),
                                blue: (169)
                            },
                            AsepritePaletteColor {
                                red: (212),
                                green: (184),
                                blue: (184)
                            },
                            AsepritePaletteColor {
                                red: (234),
                                green: (224),
                                blue: (221)
                            },
                            AsepritePaletteColor {
                                red: (241),
                                green: (235),
                                blue: (219)
                            },
                            AsepritePaletteColor {
                                red: (221),
                                green: (206),
                                blue: (191)
                            },
                            AsepritePaletteColor {
                                red: (189),
                                green: (164),
                                blue: (153)
                            },
                            AsepritePaletteColor {
                                red: (136),
                                green: (110),
                                blue: (106)
                            },
                            AsepritePaletteColor {
                                red: (89),
                                green: (77),
                                blue: (77)
                            },
                            AsepritePaletteColor {
                                red: (51),
                                green: (39),
                                blue: (42)
                            },
                            AsepritePaletteColor {
                                red: (178),
                                green: (148),
                                blue: (118)
                            },
                            AsepritePaletteColor {
                                red: (225),
                                green: (191),
                                blue: (137)
                            },
                            AsepritePaletteColor {
                                red: (248),
                                green: (227),
                                blue: (152)
                            },
                            AsepritePaletteColor {
                                red: (255),
                                green: (233),
                                blue: (227)
                            },
                            AsepritePaletteColor {
                                red: (253),
                                green: (201),
                                blue: (201)
                            },
                            AsepritePaletteColor {
                                red: (246),
                                green: (162),
                                blue: (168)
                            },
                            AsepritePaletteColor {
                                red: (226),
                                green: (114),
                                blue: (133)
                            },
                            AsepritePaletteColor {
                                red: (178),
                                green: (82),
                                blue: (102)
                            },
                            AsepritePaletteColor {
                                red: (100),
                                green: (54),
                                blue: (75)
                            },
                            AsepritePaletteColor {
                                red: (42),
                                green: (30),
                                blue: (35)
                            }
                        ]
                    }]
                }
            }
        )
    }

    #[test]
    fn parse_frame0_chunk2() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK2]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk = ps.read_chunk().unwrap();

        assert_eq!(ps.bytes_read, 31);
        assert_eq!(
            chunk,
            AsepriteFrameChunk {
                header: AsepriteFrameChunkHeader {
                    size: (31),
                    chunk_type: ASEPRITE_CHUNK_LAYER,
                },
                data: AsepriteFrameChunkData::Layer {
                    flags: FlagsWord(3),
                    layer_type: (0),
                    child_level: (0),
                    default_width_ignored: (0),
                    default_height_ignored: (0),
                    blend_mode: (0),
                    opacity: (255),
                    zero_reserved: [0; 3],
                    name: AsepriteString {
                        length: (7),
                        characters: b"Layer 1".into(),
                        actual_string: "Layer 1".into(),
                    },
                    tileset_index: None,
                    uuid: None
                }
            }
        )
    }

    #[test]
    fn parse_frame0_chunk3() {
        let mut reader = Cursor::new(&TEST0[TEST0_FRAME0_CHUNK3]);

        let mut ps = AsepriteParser::from_reader(&mut reader);

        let chunk = ps.read_chunk().unwrap();

        assert_eq!(ps.bytes_read, 189);
        assert_eq!(
            chunk,
            AsepriteFrameChunk {
                header: AsepriteFrameChunkHeader {
                    size: (189),
                    chunk_type: ASEPRITE_CHUNK_CEL,
                },
                data: AsepriteFrameChunkData::Cel {
                    layer_index: (0),
                    x: (0),
                    y: (0),
                    opacity_level: (255),
                    cel_type: ASEPRITE_CEL_TYPE_COMPRESSED_IMAGE,
                    z_index: (0),
                    zero_reserved: [0; 5],
                    data: AsepriteCelData::CompressedImage {
                        width: (64),
                        height: (42),
                        pixel_data: vec![
                            0x78, 0x9C, 0xED, 0xDA, 0xC1, 0x09, 0x80, 0x30, 0x0C, 0x85, 0x61, 0x41,
                            0x1D, 0x52, 0x9C, 0xC0, 0x0D, 0x3C, 0xB9, 0x80, 0xDB, 0x74, 0x24, 0x17,
                            0xA9, 0x44, 0x08, 0xE4, 0xA0, 0x9E, 0xC4, 0x07, 0xCD, 0x5F, 0x78, 0xF4,
                            0x9A, 0xAF, 0x69, 0x4F, 0x4D, 0xD7, 0x3D, 0xAF, 0x71, 0xE8, 0x6B, 0xCB,
                            0x79, 0xA1, 0x5F, 0xF6, 0xB2, 0xAF, 0xF5, 0x28, 0x5B, 0x93, 0x31, 0xDB,
                            0xD3, 0x19, 0xB4, 0x6E, 0xF7, 0xDC, 0xF9, 0xB3, 0xD8, 0xA3, 0x3F, 0xBE,
                            0x89, 0x2C, 0x76, 0xF7, 0x5B, 0x96, 0x79, 0xBA, 0xDC, 0xD9, 0x92, 0xB1,
                            0xE7, 0x9E, 0xE8, 0x57, 0xD7, 0xA2, 0xBE, 0xFF, 0xEA, 0x3A, 0xF0, 0xE3,
                            0xC7, 0x8F, 0x1F, 0x3F, 0x7E, 0xFC, 0xF8, 0xF1, 0xE3, 0xC7, 0x8F, 0x1F,
                            0x3F, 0x7E, 0xFC, 0xF8, 0xF1, 0xE3, 0xC7, 0x8F, 0x1F, 0x3F, 0x7E, 0xFC,
                            0xF8, 0xF1, 0xE3, 0xC7, 0x8F, 0xFF, 0x4B, 0x7F, 0xC6, 0x3F, 0xF0, 0xE8,
                            0xB7, 0x19, 0x08, 0x75, 0x3D, 0x2A, 0xBF, 0xF5, 0x3E, 0xB3, 0xDF, 0xE7,
                            0x5F, 0x7C, 0x57, 0xD7, 0xF5, 0x47, 0xE2, 0xFC, 0x9B, 0x7A, 0x0E, 0x51,
                            0x15, 0xB3, 0x9F, 0xD2, 0xDF, 0x30, 0x8B,
                        ],
                    },
                }
            }
        )
    }

    #[test]
    fn check_parser_state_after_full() {
        let mut reader = Cursor::new(&TEST0);

        let mut parser = AsepriteParser::from_reader(&mut reader);

        let _ = parser.read_file();

        assert_eq!(parser.bytes_read, 780);
        assert_eq!(parser.pixel_format, PixelFormat::Rgba);
        assert!(!parser.layer_has_uuid);
    }

    #[test]
    fn parse_palette_chunk() {
        let mut reader = Cursor::new([
            0x86, 0x00, 0x00, 0x00, 0x19, 0x20, 0x12, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x11, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x04, 0x03, 0xFF, 0x00, 0x00, 0x0E, 0x0C,
            0x0C, 0xFF, 0x00, 0x00, 0x17, 0x15, 0x16, 0xFF, 0x00, 0x00, 0x17, 0x18, 0x19, 0xFF,
            0x00, 0x00, 0x2D, 0x1B, 0x1E, 0xFF, 0x00, 0x00, 0x2C, 0x34, 0x38, 0xFF, 0x00, 0x00,
            0x37, 0x33, 0x34, 0xFF, 0x00, 0x00, 0x61, 0x27, 0x21, 0xFF, 0x00, 0x00, 0x46, 0x54,
            0x56, 0xFF, 0x00, 0x00, 0x59, 0x57, 0x57, 0xFF, 0x00, 0x00, 0x69, 0x5B, 0x59, 0xFF,
            0x00, 0x00, 0xB9, 0x45, 0x1D, 0xFF, 0x00, 0x00, 0x80, 0x7B, 0x7A, 0xFF, 0x00, 0x00,
            0xB2, 0x8B, 0x78, 0xFF, 0x00, 0x00, 0xE2, 0xB2, 0x7E, 0xFF, 0x00, 0x00, 0x64, 0x87,
            0x8C, 0xFF, 0x00, 0x00, 0xA6, 0x9E, 0x9A, 0xFF,
        ]);

        let mut parser = AsepriteParser::from_reader(&mut reader);

        let chunk = parser.read_chunk().unwrap();

        assert_eq!(parser.bytes_read, 134);
        assert_eq!(
            chunk,
            AsepriteFrameChunk {
                header: AsepriteFrameChunkHeader {
                    size: 134,
                    chunk_type: ASEPRITE_CHUNK_PALETTE
                },
                data: AsepriteFrameChunkData::Palette {
                    palette_size_total: 18,
                    color_index_first: 0,
                    color_index_last: 17,
                    zero_reserved: [0; 8],
                    actual_entry_count: 18,
                    entries: vec![
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 0,
                            green: 0,
                            blue: 0,
                            alpha: 0,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 5,
                            green: 4,
                            blue: 3,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 14,
                            green: 12,
                            blue: 12,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 23,
                            green: 21,
                            blue: 22,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 23,
                            green: 24,
                            blue: 25,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 45,
                            green: 27,
                            blue: 30,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 44,
                            green: 52,
                            blue: 56,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 55,
                            green: 51,
                            blue: 52,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 97,
                            green: 39,
                            blue: 33,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 70,
                            green: 84,
                            blue: 86,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 89,
                            green: 87,
                            blue: 87,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 105,
                            green: 91,
                            blue: 89,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 185,
                            green: 69,
                            blue: 29,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 128,
                            green: 123,
                            blue: 122,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 178,
                            green: 139,
                            blue: 120,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 226,
                            green: 178,
                            blue: 126,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 100,
                            green: 135,
                            blue: 140,
                            alpha: 255,
                            color_name: None
                        },
                        AsepriteFrameChunkPaletteEntry {
                            flags: FlagsWord(0),
                            red: 166,
                            green: 158,
                            blue: 154,
                            alpha: 255,
                            color_name: None
                        }
                    ]
                }
            }
        )
    }
}
