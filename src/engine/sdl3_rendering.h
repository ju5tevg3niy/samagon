#pragma once
#include <SDL3/SDL_render.h>
#include <SDL3/SDL_surface.h>
#include <SDL3/SDL_video.h>
#include <stdint.h>

SDL_Renderer*
smgn_sdl_renderer_create(SDL_Window* window);

void
smgn_sdl_renderer_nuke(SDL_Renderer* renderer);

bool
smgn_sdl_renderer_start(SDL_Renderer* renderer,
                        uint8_t r,
                        uint8_t g,
                        uint8_t b);

bool
smgn_sdl_renderer_finish(SDL_Renderer* renderer);

bool
smgn_sdl_renderer_render_texture(SDL_Renderer* renderer,
                                 SDL_Texture* texture,
                                 float x,
                                 float y);

void
smgn_sdl_renderer_nuke_texture(SDL_Texture* texture);

bool
smgn_sdl_renderer_set_vsync(SDL_Renderer* renderer, int vsync);

bool
smgn_sdl_renderer_get_current_output_size(SDL_Renderer* renderer,
                                          int* w,
                                          int* h);

bool
smgn_sdl_renderer_render_debug_text(SDL_Renderer* renderer,
                                    float x,
                                    float y,
                                    const char* text);

bool
smgn_sdl_renderer_set_draw_color(SDL_Renderer* renderer,
                                 uint8_t r,
                                 uint8_t g,
                                 uint8_t b,
                                 uint8_t a);

SDL_Texture*
smgn_sdl_renderer_create_texture_from_surface(SDL_Renderer* renderer,
                                              SDL_Surface* surface);
