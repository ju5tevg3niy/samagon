#pragma once
#include <SDL3/SDL_video.h>

SDL_Window*
smgn_sdl_window_create();

void
smgn_sdl_window_nuke(SDL_Window* window);

bool
smgn_sdl_window_set_title(SDL_Window* window, const char* title);

bool
smgn_sdl_window_set_resizable(SDL_Window* window, bool resizable);
