#include "sdl3_image.h"
#include "sdl3_utils.h"
#include <SDL3/SDL_render.h>
#include <SDL3_image/SDL_image.h>

SDL_Texture*
smgn_sdl_load_texture(SDL_Renderer* renderer, const char* image_path)
{
  TRACE_FUNC

  SDL_Texture* texture;

  CHECK_VAR(texture, IMG_LoadTexture, renderer, image_path);

  return texture;
}
