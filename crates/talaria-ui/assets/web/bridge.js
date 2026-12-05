// Run in an artifact's main frame on the Mac, after guard.js (ADR 0016 amendment: interactive artifacts).
// `window.talaria` is the page's only way to reach Talaria: save the person's changes to the artifact's own
// data (update) and ask for one of the artifact's declared actions (run). Talaria decides which artifact a
// message is about and checks everything; this script only numbers requests and settles their promises.
(() => {
  const handlers = window.webkit && window.webkit.messageHandlers;
  const handler = handlers && handlers.talaria;
  if (!handler) return;
  const post = handler.postMessage.bind(handler);
  const waiting = new Map();
  let next = 1;
  const call = msg => new Promise((resolve, reject) => {
    const id = next++;
    let text;
    try { text = JSON.stringify(Object.assign({}, msg, { id })) } catch (e) { reject(new Error('the request is not JSON')); return }
    waiting.set(id, { resolve, reject });
    post(text);
  });
  Object.defineProperty(window, '__talariaReply', {
    value: (id, answer) => {
      const w = waiting.get(id);
      if (!w) return;
      waiting.delete(id);
      if (answer && answer.ok) w.resolve(answer); else w.reject(new Error((answer && answer.error) || 'Talaria refused'));
    },
  });
  const api = Object.freeze({
    /** Saves changes to this artifact's data: [{op: 'set'|'remove'|'append'|'merge', path: [...], value}]. */
    update: changes => call({ call: 'update', changes }),
    /** Asks Talaria to run one of this artifact's declared actions in a background session. */
    run: (action, values) => call({ call: 'run', action, values: values || {} }),
  });
  Object.defineProperty(window, 'talaria', { value: api, enumerable: true });
})();
