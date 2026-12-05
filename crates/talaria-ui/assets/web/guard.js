// Run first in every frame of an artifact's page, on the Mac and the phone (ADR 0016).
(() => {
  // No WebRTC (it can reach any host), camera, microphone or location.
  const gone = (o, n) => { try { Object.defineProperty(o, n, { value: undefined, writable: false, configurable: false }) } catch (e) {} };
  ['RTCPeerConnection', 'webkitRTCPeerConnection', 'RTCDataChannel', 'RTCIceCandidate', 'RTCSessionDescription',
    'RTCRtpSender', 'RTCRtpReceiver', 'RTCRtpTransceiver', 'RTCDtlsTransport', 'RTCIceTransport', 'RTCSctpTransport',
    'RTCCertificate', 'RTCPeerConnectionIceEvent', 'RTCDTMFSender', 'RTCEncodedAudioFrame', 'RTCEncodedVideoFrame',
    'RTCRtpScriptTransform'].forEach(n => gone(window, n));
  ['mediaDevices', 'geolocation', 'getUserMedia', 'webkitGetUserMedia'].forEach(n => gone(Navigator.prototype, n));
  // WebKit connects to a clicked link's host before asking whether it may go there (the name alone can
  // carry data). So no link ever handles a click: a script's is not made, a person's only scrolls.
  const apply = Reflect.apply, get = (o, n) => Object.getOwnPropertyDescriptor(o, n).get;
  const parent = get(Node.prototype, 'parentNode'), name = get(Element.prototype, 'localName'), host = get(ShadowRoot.prototype, 'host');
  const attr = Element.prototype.getAttribute, byId = Document.prototype.getElementById, scroll = Element.prototype.scrollIntoView;
  const stop = Event.prototype.preventDefault, path = Event.prototype.composedPath, target = get(Event.prototype, 'target');
  const type = get(Event.prototype, 'type'), trusted = e => e.isTrusted; // isTrusted cannot be redefined
  const read = (f, o) => { try { return apply(f, o, []) } catch (e) { return null } };
  const link = n => { const l = read(name, n); return l === 'a' || l === 'area' };
  const within = n => { for (; n; n = read(parent, n) || read(host, n)) if (link(n)) return true; return false };
  const fix = (o, n, v) => Object.defineProperty(o, n, { value: v, writable: false, configurable: false });
  const click = HTMLElement.prototype.click, send = EventTarget.prototype.dispatchEvent;
  fix(HTMLElement.prototype, 'click', function () { if (!within(this)) apply(click, this, []) });
  fix(EventTarget.prototype, 'dispatchEvent', function (e) { return within(this) && read(type, e) === 'click' ? true : apply(send, this, [e]) });
  const listen = EventTarget.prototype.addEventListener;
  for (const kind of ['click', 'auxclick']) apply(listen, window, [kind, e => {
    if (!trusted(e)) return;
    const nodes = apply(path, e, []);
    let plain = false;
    for (let i = 0; i < nodes.length; i++) {
      const l = read(name, nodes[i]);
      if (l === 'input' || l === 'label' || l === 'button' || l === 'select' || l === 'option' || l === 'summary' || l === 'textarea' || l === 'video' || l === 'audio') plain = true;
      if (l !== 'a' && l !== 'area') continue;
      apply(stop, e, []);
      const to = apply(attr, nodes[i], ['href']) || '';
      const at = to[0] === '#' && apply(byId, document, [decodeURIComponent(to.slice(1))]);
      if (at) apply(scroll, at, []);
      return;
    }
    if (!plain) apply(stop, e, []); // a link hidden in a closed shadow tree shows here only as its host
  }, { capture: true, passive: false }]);
  // Reopening the document would take the listener away.
  const write = Document.prototype.write, loading = get(Document.prototype, 'readyState');
  for (const n of ['write', 'writeln']) fix(Document.prototype, n, function (...a) { if (read(loading, this) === 'loading') apply(write, this, a) });
  fix(Document.prototype, 'open', function () { return this });
})();
