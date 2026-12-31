// The Rust side (crates/shell/src/ios.rs). Call only from the main thread.
#ifndef MEB_H
#define MEB_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct Native Native;
/// left, right: how much of those edges the notch and rounded corners take.
/// saved: what the last save request held, or "". begin: "" for the menu, or a name as in crates/shell/src/lib.rs.
Native *_Nullable meb_create(void *_Nonnull layer, uint32_t w, uint32_t h, float left, float right, const char *_Nonnull saved, const char *_Nonnull begin, uint32_t seed);
void meb_resize(Native *_Nonnull p, uint32_t w, uint32_t h, float left, float right);
void meb_frame(Native *_Nonnull p);
/// kind: 0 down, 1 move, 2 up, 3 cancelled. Physical pixels.
void meb_pointer(Native *_Nonnull p, uint32_t kind, float x, float y);
/// kind: 0 sound (which, volume), 1 haptic, 2 music, 3 save, 4 open link, 5 ask for a name, 6 leave. False if there is nothing more.
bool meb_poll(Native *_Nonnull p, uint32_t *_Nonnull kind, uint32_t *_Nonnull which, float *_Nonnull volume);
/// What goes with the last request, as UTF-8 without an end mark; valid until the next meb_poll.
const uint8_t *_Nonnull meb_text(Native *_Nonnull p, size_t *_Nonnull len);
/// The answer to kind 5.
void meb_answer(Native *_Nonnull p, const char *_Nonnull text);
/// What the address in crates/app/src/update.rs answered.
void meb_news(Native *_Nonnull p, const char *_Nonnull feed);
void meb_report(Native *_Nonnull p, char *_Nonnull buf, size_t len);
void meb_destroy(Native *_Nonnull p);
#endif
