#include "../core/core.h"
#include <stdlib.h>
// phone/link/lib: Tailscale inside the app.
int link_start(char *dir, char *control);
char *link_status(void);
void link_network(char *name);
int link_dial(char *addr, int seconds);
void link_forget(void);
