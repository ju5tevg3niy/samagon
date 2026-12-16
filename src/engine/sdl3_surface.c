#include "sdl3_surface.h"
#include "sdl3_utils.h"
#include <SDL3/SDL_pixels.h>
#include <SDL3/SDL_surface.h>

SDL_Surface*
smgn_sdl_surface_create(int width, int height, SDL_PixelFormat format)
{
  TRACE_FUNC

  SDL_Surface* surface;

  CHECK_VAR(surface, SDL_CreateSurface, width, height, format);

  return surface;
}

void
smgn_sdl_surface_nuke(SDL_Surface* surface)
{
  TRACE_FUNC

  SDL_DestroySurface(surface);
}
