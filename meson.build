project(
    'samagon',
    'c',
    meson_version: '>= 1.11.0',
    version: '0.1',
    default_options: [
        'warning_level=3',
        'c_std=c23',
        'b_ndebug=if-release',
    ],
)

sdl3 = dependency('sdl3')
sdl3_image = dependency('sdl3-image')
# flecs = dependency('flecs')


# Also update build.rs!!!!
library(
    'samagon',
    'src/engine/sdl3.c',
    'src/engine/sdl3.h',
    'src/engine/sdl3_events.c',
    'src/engine/sdl3_events.h',
    'src/engine/sdl3_image.c',
    'src/engine/sdl3_image.h',
    'src/engine/sdl3_rendering.c',
    'src/engine/sdl3_rendering.h',
    'src/engine/sdl3_surface.c',
    'src/engine/sdl3_surface.h',
    'src/engine/sdl3_windowing.c',
    'src/engine/sdl3_windowing.h',
    'src/smgn_utils.h',
    dependencies: [
        sdl3,
        sdl3_image,
    ],
    include_directories: [
        'src/',
    ],
)
