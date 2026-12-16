#pragma once
#include <SDL3/SDL_pixels.h>
#include <SDL3/SDL_surface.h>

SDL_Surface*
smgn_sdl_surface_create(int width, int height, SDL_PixelFormat format);

void
smgn_sdl_surface_nuke(SDL_Surface* surface);
