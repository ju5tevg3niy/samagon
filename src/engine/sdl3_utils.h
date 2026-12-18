#pragma once
#include <SDL3/SDL_error.h>
#include <SDL3/SDL_log.h>

#ifndef NDEBUG
#define TRACE_FUNC                                                             \
  SDL_LogTrace(SDL_LOG_CATEGORY_APPLICATION, "Called %s", __func__);
#else
#define TRACE_FUNC
#endif

#define CHECK_BOOL(SDL_FUNC, ...)                                              \
  do {                                                                         \
    bool ret = SDL_FUNC(__VA_ARGS__);                                          \
                                                                               \
    if (!ret) {                                                                \
      SDL_LogError(SDL_LOG_CATEGORY_APPLICATION,                               \
                   "failed to call " #SDL_FUNC ": %s",                         \
                   SDL_GetError());                                            \
      return false;                                                            \
    }                                                                          \
  } while (0);

#define CHECK_VAR(variable, SDL_FUNC, ...)                                     \
  do {                                                                         \
    variable = SDL_FUNC(__VA_ARGS__);                                          \
                                                                               \
    if (!variable) {                                                           \
      SDL_LogError(SDL_LOG_CATEGORY_APPLICATION,                               \
                   "failed to call " #SDL_FUNC ": %s",                         \
                   SDL_GetError());                                            \
    }                                                                          \
  } while (0);

#define CHECK_VAR_RET_BOOL(variable, SDL_FUNC, ...)                            \
  do {                                                                         \
    variable = SDL_FUNC(__VA_ARGS__);                                          \
                                                                               \
    if (!variable) {                                                           \
      SDL_LogError(SDL_LOG_CATEGORY_APPLICATION,                               \
                   "failed to call " #SDL_FUNC ": %s",                         \
                   SDL_GetError());                                            \
                                                                               \
      return false;                                                            \
    }                                                                          \
  } while (0);
