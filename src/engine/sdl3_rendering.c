#include "sdl3_rendering.h"
#include "sdl3_utils.h"
#include <SDL3/SDL_pixels.h>
#include <SDL3/SDL_rect.h>
#include <SDL3/SDL_render.h>
#include <SDL3/SDL_surface.h>
#include <SDL3/SDL_video.h>
#include <stdint.h>

SDL_Renderer*
smgn_sdl_renderer_create(SDL_Window* window)
{
  TRACE_FUNC

  SDL_Renderer* renderer;

  CHECK_VAR(renderer, SDL_CreateRenderer, window, NULL);

  return renderer;
}

void
smgn_sdl_renderer_nuke(SDL_Renderer* renderer)
{
  TRACE_FUNC

  SDL_DestroyRenderer(renderer);
}

bool
smgn_sdl_renderer_start(SDL_Renderer* renderer, uint8_t r, uint8_t g, uint8_t b)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_SetRenderDrawColor, renderer, r, g, b, SDL_ALPHA_OPAQUE);
  CHECK_BOOL(SDL_RenderClear, renderer);

  return true;
}

bool
smgn_sdl_renderer_finish(SDL_Renderer* renderer)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_RenderPresent, renderer);

  return true;
}

bool
smgn_sdl_renderer_render_texture(SDL_Renderer* renderer,
                                 SDL_Texture* texture,
                                 float x,
                                 float y)
{
  TRACE_FUNC

  float texture_w;
  float texture_h;

  CHECK_BOOL(SDL_GetTextureSize, texture, &texture_w, &texture_h);

  SDL_FRect dstrect = {
    .x = x,
    .y = y,
    .w = texture_w,
    .h = texture_h,
  };

  CHECK_BOOL(SDL_RenderTexture, renderer, texture, nullptr, &dstrect);

  return true;
}

void
smgn_sdl_renderer_nuke_texture(SDL_Texture* texture)
{
  TRACE_FUNC

  SDL_DestroyTexture(texture);
}

bool
smgn_sdl_renderer_set_vsync(SDL_Renderer* renderer, int vsync)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_SetRenderVSync, renderer, vsync);

  return true;
}

bool
smgn_sdl_renderer_get_current_output_size(SDL_Renderer* renderer,
                                          int* w,
                                          int* h)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_GetCurrentRenderOutputSize, renderer, w, h);

  return true;
}

bool
smgn_sdl_renderer_render_debug_text(SDL_Renderer* renderer,
                                    float x,
                                    float y,
                                    const char* text)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_RenderDebugText, renderer, x, y, text);

  return true;
}

bool
smgn_sdl_renderer_set_draw_color(SDL_Renderer* renderer,
                                 uint8_t r,
                                 uint8_t g,
                                 uint8_t b,
                                 uint8_t a)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_SetRenderDrawColor, renderer, r, g, b, a);

  return true;
}

SDL_Texture*
smgn_sdl_renderer_create_texture_from_surface(SDL_Renderer* renderer,
                                              SDL_Surface* surface)
{
  TRACE_FUNC

  SDL_Texture* texture;

  CHECK_VAR(texture, SDL_CreateTextureFromSurface, renderer, surface);

  return texture;
}
