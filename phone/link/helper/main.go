// talaria-link puts Talaria on the user's own tailnet (ADR 0019). It only carries bytes: a connection
// from one of the same user's devices goes to Talaria's phone socket, where pairing is checked.
//
// Talaria starts it and reads one JSON status per line; "signout" on its input signs out, and it ends
// with its input, so it never outlives Talaria. It logs nothing: not to disk, not to Tailscale.
package main

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"sync"
	"syscall"
	"time"

	"tailscale.com/client/local"
	"tailscale.com/envknob"
	"tailscale.com/tsnet"
)

const port = 7433

var out sync.Mutex

func say(state, value string) {
	out.Lock()
	defer out.Unlock()
	b, _ := json.Marshal(map[string]string{"state": state, "value": value})
	os.Stdout.Write(append(b, '\n'))
}

// sameUser: only the user's own devices, whatever the tailnet's rules allow.
func sameUser(lc *local.Client, addr string) error {
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	who, err := lc.WhoIs(ctx, addr)
	if err != nil {
		return err
	}
	st, err := lc.StatusWithoutPeers(ctx)
	if err != nil {
		return err
	}
	if who.Node.IsTagged() || who.UserProfile == nil || st.Self == nil || who.UserProfile.ID != st.Self.UserID {
		return errors.New("another user")
	}
	return nil
}

type half interface{ CloseWrite() error }

func carry(c net.Conn, lc *local.Client, socket string) {
	defer c.Close()
	if sameUser(lc, c.RemoteAddr().String()) != nil {
		return
	}
	t, err := net.Dial("unix", socket)
	if err != nil {
		return
	}
	defer t.Close()
	done := make(chan struct{}, 2)
	pipe := func(to, from net.Conn) {
		io.Copy(to, from)
		if h, ok := to.(half); ok {
			h.CloseWrite()
		}
		done <- struct{}{}
	}
	go pipe(t, c)
	go pipe(c, t)
	<-done
}

func main() {
	if len(os.Args) != 3 {
		os.Exit(2)
	}
	socket, dir := os.Args[1], os.Args[2]
	envknob.SetNoLogsNoSupport()
	if err := os.MkdirAll(dir, 0o700); err != nil {
		say("failed", "Could not make a folder for the connection.")
		os.Exit(1)
	}
	// One at a time: the one before may still be signing out.
	if lock, err := os.OpenFile(dir+".lock", os.O_CREATE|os.O_RDWR, 0o600); err == nil {
		syscall.Flock(int(lock.Fd()), syscall.LOCK_EX)
		defer lock.Close()
	}
	quiet := func(string, ...any) {}
	s := &tsnet.Server{Dir: dir, Hostname: "talaria", ControlURL: os.Getenv("TALARIA_LINK_CONTROL"), Logf: quiet, UserLogf: quiet}
	if err := s.Start(); err != nil {
		say("failed", "Tailscale could not start.")
		os.Exit(1)
	}
	defer s.Close()
	lc, err := s.LocalClient()
	if err != nil {
		say("failed", "Tailscale could not start.")
		os.Exit(1)
	}
	go func() {
		in := bufio.NewScanner(os.Stdin)
		for in.Scan() {
			if in.Text() == "signout" {
				lc.Logout(context.Background())
				break
			}
		}
		s.Close()
		os.Exit(0)
	}()
	ln, err := s.Listen("tcp", fmt.Sprintf(":%d", port))
	if err != nil {
		say("failed", "Talaria could not listen on your tailnet.")
		os.Exit(1)
	}
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			go carry(c, lc, socket)
		}
	}()
	last := ""
	tell := func(state, value string) {
		if k := state + value; k != last {
			last = k
			say(state, value)
		}
	}
	for ; ; time.Sleep(time.Second) {
		st, err := lc.StatusWithoutPeers(context.Background())
		switch {
		case err != nil:
		case st.BackendState == "Running" && len(st.TailscaleIPs) > 0:
			tell("ready", fmt.Sprintf("%s:%d", st.TailscaleIPs[0], port))
		case st.AuthURL != "":
			tell("sign_in", st.AuthURL)
		case st.BackendState == "NeedsMachineAuth":
			tell("failed", "Your tailnet's admin has to approve this Mac first.")
		default:
			tell("starting", "")
		}
	}
}
