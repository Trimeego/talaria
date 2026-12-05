// xcrun swiftc -parse-as-library -o /tmp/opening Talaria/Data.swift opening-test.swift && /tmp/opening
@main struct Test {
    static func item(_ id: String, _ state: String, _ at: Double) -> Item { Item(p: "default", id: id, state: state, title: id, at: at) }
    static func main() {
        let now = 1_800_000_000.0
        func check(_ what: String, _ h: Home, _ want: Opening) { precondition(Opening.choose(h, now: now) == want, what); print("ok ", what) }
        let recent = item("recent", "idle", now - 60), older = item("older", "working", now - 900), old = item("old", "idle", now - 4000)
        let session = Opening.session(At(p: "default", id: "recent"))
        check("what needs help comes first", Home(sessions: [recent, item("ask", "needs", now - 9000)]), .now)
        check("a failed one counts", Home(sessions: [recent, item("bad", "failed", now - 9000)]), .now)
        check("so does a terminal", Home(sessions: [recent], terminals: [Term(id: "t", panes: ["t"], p: "default", title: "t", state: "needs")]), .now)
        check("then the latest session", Home(sessions: [older, recent]), session)
        check("if active within the hour", Home(sessions: [old]), .projects)
        check("else projects", Home(), .projects)
    }
}
