use crate::*;

pub fn get_cel_type_name(cel_type: AsepriteWord) -> &'static str {
    match cel_type {
        ASEPRITE_CEL_TYPE_RAW => "Raw Image Data",
        ASEPRITE_CEL_TYPE_LINKED_CEL => "Linked Cel",
        ASEPRITE_CEL_TYPE_COMPRESSED_IMAGE => "Compressed Image",
        ASEPRITE_CEL_TYPE_COMPRESSED_TILEMAP => "Compressed Tilemap",
        _ => "Unknown",
    }
}

pub fn get_blend_mode_name(blend_mode: AsepriteWord) -> &'static str {
    match blend_mode {
        ASEPRITE_LAYER_BLEND_MODE_NORMAL => "Normal",
        ASEPRITE_LAYER_BLEND_MODE_MULTIPLY => "Multiply",
        ASEPRITE_LAYER_BLEND_MODE_SCREEN => "Screen",
        ASEPRITE_LAYER_BLEND_MODE_OVERLAY => "Overlay",
        ASEPRITE_LAYER_BLEND_MODE_DARKEN => "Darken",
        ASEPRITE_LAYER_BLEND_MODE_LIGHTEN => "Lighten",
        ASEPRITE_LAYER_BLEND_MODE_COLOR_DODGE => "Color dodge",
        ASEPRITE_LAYER_BLEND_MODE_COLOR_BURN => "Color burn",
        ASEPRITE_LAYER_BLEND_MODE_HARD_LIGHT => "Hard light",
        ASEPRITE_LAYER_BLEND_MODE_SOFT_LIGHT => "Soft light",
        ASEPRITE_LAYER_BLEND_MODE_DIFFERENCE => "Difference",
        ASEPRITE_LAYER_BLEND_MODE_EXCLUSION => "Exclusion",
        ASEPRITE_LAYER_BLEND_MODE_HUE => "Hue",
        ASEPRITE_LAYER_BLEND_MODE_SATURATION => "Saturation",
        ASEPRITE_LAYER_BLEND_MODE_COLOR => "Color",
        ASEPRITE_LAYER_BLEND_MODE_LUMINOSITY => "Luminosity",
        ASEPRITE_LAYER_BLEND_MODE_ADDITION => "Addition",
        ASEPRITE_LAYER_BLEND_MODE_SUBTRACT => "Subtract",
        ASEPRITE_LAYER_BLEND_MODE_DIVIDE => "Divide",
        _ => "Unknown",
    }
}

pub fn get_layer_type_name(layer_type: AsepriteWord) -> &'static str {
    match layer_type {
        ASEPRITE_LAYER_TYPE_NORMAL => "Normal (image)",
        ASEPRITE_LAYER_TYPE_GROUP => "Group",
        ASEPRITE_LAYER_TYPE_TILEMAP => "Tilemap",
        _ => "Unknown",
    }
}

pub fn get_color_depth_name(color_depth: AsepriteWord) -> &'static str {
    match color_depth {
        ASEPRITE_HEADER_COLOR_DEPTH_RGBA => "RGBA",
        ASEPRITE_HEADER_COLOR_DEPTH_GRAYSCALE => "Grayscale",
        ASEPRITE_HEADER_COLOR_DEPTH_INDEXED => "Indexed",
        _ => "Unknown",
    }
}

pub fn get_chunk_name(chunk_type: AsepriteWord) -> &'static str {
    match chunk_type {
        ASEPRITE_CHUNK_OLD_PALETTE => "Old palette",
        ASEPRITE_CHUNK_OLD_PALETTE_6BIT => "Old palette (6 bit colors)",
        ASEPRITE_CHUNK_LAYER => "Layer",
        ASEPRITE_CHUNK_CEL => "Cel",
        ASEPRITE_CHUNK_CEL_EXTRA => "Cel extra",
        ASEPRITE_CHUNK_COLOR_PROFILE => "Color profile",
        ASEPRITE_CHUNK_EXTERNAL_FILES => "External files",
        ASEPRITE_CHUNK_MASK => "Mask (DEPRECATED)",
        ASEPRITE_CHUNK_PATH => "Path (UNUSED)",
        ASEPRITE_CHUNK_TAGS => "Tags",
        ASEPRITE_CHUNK_PALETTE => "Palette",
        ASEPRITE_CHUNK_USER_DATA => "User data",
        ASEPRITE_CHUNK_SLICE => "Slice",
        ASEPRITE_CHUNK_TILESET => "Tileset",
        _ => "Unknown",
    }
}

pub fn get_color_profile_name(profile_type: AsepriteWord) -> &'static str {
    match profile_type {
        ASEPRITE_COLOR_PROFILE_TYPE_NONE => "No color profile",
        ASEPRITE_COLOR_PROFILE_TYPE_SRGB => "sRGB",
        ASEPRITE_COLOR_PROFILE_TYPE_ICC => "Embedded ICC",
        _ => "Unknown",
    }
}
