#pragma once
#include <stddef.h>
#include <stdint.h>
// One terminal screen, drawn by the same engine as Talaria on the Mac. Not thread safe.
void *core_new(uint16_t cols, uint16_t rows);
void core_free(void *t);
void core_feed(void *t, const uint8_t *bytes, size_t len);
void core_resize(void *t, uint16_t cols, uint16_t rows, uint16_t cell_w, uint16_t cell_h);
// Scrolls by lines (up is negative). 1: a full-screen program is showing, which scrolls by itself.
// 2: it takes the mouse's wheel.
int core_scroll(void *t, int lines);
// 1 when the program asked for pastes to be marked as such.
int core_bracketed(void *t);
// 1 while the program has a frame open (synchronized output): draw once it closes, or after a second.
int core_holding(void *t);
// JSON: {"cursor":[x,y]|null,"rows":[[[column,width,"text",0xfg,0xbg|-1,bold],…],…]}. Free with core_text_free.
char *core_frame(void *t);
void core_text_free(char *s);
