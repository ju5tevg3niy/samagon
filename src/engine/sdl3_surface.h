#pragma once
#include <SDL3/SDL_pixels.h>
#include <SDL3/SDL_surface.h>
#include <stdint.h>

SDL_Surface*
smgn_sdl_surface_create(int width, int height, SDL_PixelFormat format);

void
smgn_sdl_surface_nuke(SDL_Surface* surface);

bool
smgn_sdl_surface_write_pixels(SDL_Surface* target_surface,
                              int width,
                              int height,
                              SDL_PixelFormat format,
                              const uint8_t* source_pixels,
                              int pitch,
                              int x,
                              int y);
