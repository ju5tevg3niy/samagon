#include "sdl3_surface.h"
#include "sdl3_utils.h"
#include <SDL3/SDL_pixels.h>
#include <SDL3/SDL_rect.h>
#include <SDL3/SDL_surface.h>
#include <stdint.h>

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

bool
smgn_sdl_surface_write_pixels(SDL_Surface* target_surface,
                              int width,
                              int height,
                              SDL_PixelFormat format,
                              const uint8_t* source_pixels,
                              int pitch,
                              int x,
                              int y)
{
  TRACE_FUNC

  SDL_Surface* source_surface;

  CHECK_VAR_RET_BOOL(source_surface,
                     SDL_CreateSurfaceFrom,
                     width,
                     height,
                     format,
                     (void*)source_pixels,
                     pitch);

  SDL_Rect dstrect = {
    .x = x,
    .y = y,
    .w = 0,
    .h = 0,
  };

  CHECK_BOOL(SDL_BlitSurface,
             source_surface,
             nullptr,
             target_surface,
             &dstrect);

  SDL_DestroySurface(source_surface);

  return true;
}
