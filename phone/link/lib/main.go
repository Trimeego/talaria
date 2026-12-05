// The phone's end of the link (ADR 0019): Tailscale inside the app, behind four C functions. Our own
// rather than Tailscale's C library, so its logs to Tailscale can be turned off.
package main

/*
#include <stdlib.h>
*/
import "C"

import (
	"context"
	"encoding/json"
	"io"
	"net"
	"os"
	"strings"
	"sync"
	"syscall"
	"time"

	"tailscale.com/envknob"
	"tailscale.com/net/netmon"
	"tailscale.com/net/netns"
	"tailscale.com/tsnet"
)

var (
	mu     sync.Mutex
	server *tsnet.Server
)

// link_start joins the tailnet, keeping its state in dir. 0 when it started.
//
//export link_start
func link_start(dir, control *C.char) C.int {
	mu.Lock()
	defer mu.Unlock()
	if server != nil {
		return 0
	}
	envknob.SetNoLogsNoSupport()
	quiet := func(string, ...any) {}
	// There is no tunnel of ours to keep out of, so iOS picks the way out.
	netns.SetDisableBindConnToInterface(quiet, true)
	s := &tsnet.Server{Dir: C.GoString(dir), Hostname: "talaria-phone", ControlURL: C.GoString(control), Logf: quiet, UserLogf: quiet}
	if s.Start() != nil {
		return -1
	}
	server = s
	return 0
}

func current() *tsnet.Server {
	mu.Lock()
	defer mu.Unlock()
	return server
}

// link_network says which network the phone is on ("en0", "pdp_ip0"), first and on each change. Tailscale
// cannot tell by itself on cellular: it only knows default routes that go through a router.
//
//export link_network
func link_network(name *C.char) {
	netmon.UpdateLastKnownDefaultRouteInterface(C.GoString(name))
	if s := current(); s != nil {
		if m, ok := s.Sys().NetMon.GetOK(); ok {
			m.InjectEvent()
		}
	}
}

// link_status answers {"state":"…","url":"…","why":"…"} in Tailscale's words; free it.
//
//export link_status
func link_status() *C.char {
	r := map[string]string{"state": "Off", "url": "", "why": ""}
	if s := current(); s != nil {
		ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
		defer cancel()
		if lc, err := s.LocalClient(); err == nil {
			if st, err := lc.StatusWithoutPeers(ctx); err == nil {
				r["state"], r["url"], r["why"] = st.BackendState, st.AuthURL, strings.Join(st.Health, " ")
			}
		}
	}
	b, _ := json.Marshal(r)
	return C.CString(string(b))
}

// link_dial connects to addr and returns a socket, or -1.
//
//export link_dial
func link_dial(addr *C.char, seconds C.int) C.int {
	s := current()
	if s == nil {
		return -1
	}
	ctx, cancel := context.WithTimeout(context.Background(), time.Duration(seconds)*time.Second)
	defer cancel()
	c, err := s.Dial(ctx, "tcp", C.GoString(addr))
	if err != nil {
		return -1
	}
	fds, err := syscall.Socketpair(syscall.AF_UNIX, syscall.SOCK_STREAM, 0)
	if err != nil {
		c.Close()
		return -1
	}
	f := os.NewFile(uintptr(fds[0]), "link")
	near, err := net.FileConn(f)
	f.Close()
	if err != nil {
		c.Close()
		syscall.Close(fds[1])
		return -1
	}
	go func() {
		done := make(chan struct{}, 2)
		go func() { io.Copy(c, near); done <- struct{}{} }()
		go func() { io.Copy(near, c); done <- struct{}{} }()
		<-done
		c.Close()
		near.Close()
	}()
	return C.int(fds[1])
}

// link_forget signs this phone out of the tailnet.
//
//export link_forget
func link_forget() {
	if s := current(); s != nil {
		if lc, err := s.LocalClient(); err == nil {
			lc.Logout(context.Background())
		}
	}
}

func main() {}
