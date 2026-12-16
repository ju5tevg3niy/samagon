#include "sdl3_windowing.h"
#include "sdl3_utils.h"
#include <SDL3/SDL_video.h>

SDL_Window*
smgn_sdl_window_create()
{
  TRACE_FUNC

  SDL_WindowFlags sdl_window_flags = 0;

  SDL_Window* window;

  CHECK_VAR(window, SDL_CreateWindow, "Samagon", 640, 360, sdl_window_flags);

  return window;
}

void
smgn_sdl_window_nuke(SDL_Window* window)
{
  TRACE_FUNC

  SDL_DestroyWindow(window);
}

bool
smgn_sdl_window_set_title(SDL_Window* window, const char* title)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_SetWindowTitle, window, title);

  return true;
}

bool
smgn_sdl_window_set_resizable(SDL_Window* window, bool resizable)
{
  TRACE_FUNC

  CHECK_BOOL(SDL_SetWindowResizable, window, resizable);

  return true;
}
