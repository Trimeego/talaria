// Run in an MCP App's main frame on the Mac, after guard.js (ADR 0021). An MCP App expects to sit in an
// iframe and talk to its host with `window.parent.postMessage(message, '*')`, hearing back `message` events
// whose `source` is `window.parent`. Here the page is the top frame, so `window.parent` becomes a stand-in
// whose postMessage hands the message (as JSON) to Talaria's one handler, and Talaria's messages arrive as
// `message` events from that stand-in. Talaria checks every message; this script only carries them.
(() => {
  const handlers = window.webkit && window.webkit.messageHandlers;
  const handler = handlers && handlers.talaria;
  if (!handler) return;
  const post = handler.postMessage.bind(handler);
  const stringify = JSON.stringify, parse = JSON.parse;
  const MAX = 256 * 1024;
  const host = Object.freeze({
    postMessage(message) {
      let text;
      try { text = stringify(message) } catch (e) { return }
      if (typeof text === 'string' && text.length <= MAX) post(text);
    },
  });
  Object.defineProperty(window, 'parent', { get: () => host, configurable: false });
  const send = EventTarget.prototype.dispatchEvent;
  const define = Object.defineProperty;
  Object.defineProperty(window, '__talariaMcp', {
    value: message => {
      // A copy, so the page cannot keep a live reference to anything of Talaria's.
      const data = parse(stringify(message));
      const event = new MessageEvent('message', { data, origin: 'null' });
      define(event, 'source', { value: host });
      send.call(window, event);
    },
  });
})();
