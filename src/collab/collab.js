const ICE = {
  iceServers: [
    { urls: 'stun:stun.l.google.com:19302' },
    { urls: 'stun:global.stun.twilio.com:3478' },
    {
      urls: [
        'turn:openrelay.metered.ca:80',
        'turn:openrelay.metered.ca:443',
        'turn:openrelay.metered.ca:443?transport=tcp',
      ],
      username: 'openrelayproject',
      credential: 'openrelayproject',
    },
  ],
};

let peer = null;
let role = null;
let callback = null;
let hostConn = null;
let joinTimer = null;
const conns = new Map();

function emit(kind, from, data) {
  if (callback) callback(kind, from || '', data || '');
}

function errorText(e) {
  if (e && e.type) return String(e.type);
  return String(e);
}

function reset() {
  if (joinTimer) clearTimeout(joinTimer);
  joinTimer = null;
  try {
    for (const c of conns.values()) c.close();
    if (hostConn) hostConn.close();
    if (peer) peer.destroy();
  } catch (e) {

  }
  conns.clear();
  hostConn = null;
  peer = null;
  role = null;
}

export function collabAvailable() {
  return typeof window.Peer === 'function';
}

export function collabHost(cb) {
  reset();
  callback = cb;
  role = 'host';
  peer = new window.Peer({ config: ICE });
  peer.on('open', (id) => emit('open', id, ''));
  peer.on('connection', (conn) => {
    conn.on('open', () => {
      conns.set(conn.peer, conn);
      emit('peer-open', conn.peer, '');
    });
    conn.on('data', (d) => emit('data', conn.peer, String(d)));
    conn.on('close', () => {
      conns.delete(conn.peer);
      emit('peer-close', conn.peer, '');
    });
    conn.on('error', (e) => emit('conn-error', conn.peer, errorText(e)));
  });
  peer.on('error', (e) => emit('error', '', errorText(e)));
}

export function collabJoin(hostId, cb) {
  reset();
  callback = cb;
  role = 'guest';
  peer = new window.Peer({ config: ICE });
  peer.on('open', (id) => {
    emit('open', id, '');
    hostConn = peer.connect(hostId, { reliable: true });
    hostConn.on('open', () => {
      if (joinTimer) clearTimeout(joinTimer);
      joinTimer = null;
      emit('peer-open', hostId, '');
    });
    hostConn.on('data', (d) => emit('data', hostId, String(d)));
    hostConn.on('close', () => emit('peer-close', hostId, ''));
    hostConn.on('error', (e) => emit('error', hostId, errorText(e)));
    joinTimer = setTimeout(() => emit('error', hostId, 'timeout'), 20000);
  });
  peer.on('error', (e) => emit('error', '', errorText(e)));
}

export function collabSend(data) {
  if (role === 'host') {
    for (const c of conns.values()) if (c.open) c.send(data);
  } else if (hostConn && hostConn.open) {
    hostConn.send(data);
  }
}

export function collabSendTo(id, data) {
  const c = conns.get(id);
  if (c && c.open) c.send(data);
}

export function collabSendExcept(id, data) {
  for (const [key, c] of conns) if (key !== id && c.open) c.send(data);
}

export function collabClose() {
  reset();
  callback = null;
}

export function copyText(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).catch(() => {});
  }
}
