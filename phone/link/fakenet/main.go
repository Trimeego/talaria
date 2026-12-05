// A Tailscale control server and relay on this Mac only, so the link can be tested without an account.
package main

import (
	"fmt"
	"net/http/httptest"
	"os"
	"os/signal"
	"testing"

	"tailscale.com/net/netns"
	"tailscale.com/tstest/integration"
	"tailscale.com/tstest/integration/testcontrol"
	"tailscale.com/types/logger"
)

// tb is the little of testing.TB the helpers use.
type tb struct{ testing.TB }

func (tb) Helper()                   {}
func (tb) Cleanup(func())            {}
func (tb) Logf(string, ...any)       {}
func (tb) Fatal(a ...any)            { fmt.Fprintln(os.Stderr, a...); os.Exit(1) }
func (tb) Fatalf(f string, a ...any) { fmt.Fprintf(os.Stderr, f+"\n", a...); os.Exit(1) }
func (tb) Errorf(f string, a ...any) { fmt.Fprintf(os.Stderr, f+"\n", a...) }
func (tb) Name() string              { return "fakenet" }

func main() {
	netns.SetEnabled(false)
	c := &testcontrol.Server{DERPMap: integration.RunDERPAndSTUN(tb{}, logger.Discard, "127.0.0.1"), AllNodesSameUser: os.Getenv("OTHERS") == "", RequireAuth: len(os.Args) > 1}
	c.HTTPTestServer = httptest.NewUnstartedServer(c)
	c.HTTPTestServer.Start()
	fmt.Println(c.HTTPTestServer.URL)
	ch := make(chan os.Signal, 1)
	signal.Notify(ch, os.Interrupt)
	<-ch
}
