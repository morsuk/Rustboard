const DB = 'whiteboard';
const STORE = 'kv';

function isDesktop() {
  return !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
}

function bytesToBase64(bytes) {
  let binary = '';
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function base64ToBytes(text) {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function openDb() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

if (navigator.storage && navigator.storage.persist) {
  navigator.storage.persist().catch(() => {});
}

export async function storeGet(key) {
  if (isDesktop()) {
    try {
      const text = await window.__TAURI__.core.invoke('kv_get', { key });
      if (text) return base64ToBytes(text);
    } catch (e) {
      console.warn('native load failed', e);
    }
  }
  try {
    const db = await openDb();
    const found = await new Promise((resolve) => {
      const query = db.transaction(STORE).objectStore(STORE).get(key);
      query.onsuccess = () => resolve(query.result ? new Uint8Array(query.result) : null);
      query.onerror = () => resolve(null);
    });
    if (found) return found;
  } catch (e) {
    console.warn('IndexedDB load failed', e);
  }
  try {
    const text = localStorage.getItem('kv:' + key);
    if (text) return base64ToBytes(text);
  } catch (e) {
    /* ignore */
  }
  return null;
}

export async function storePut(key, bytes) {

  const data = bytes.slice();

  if (isDesktop()) {
    try {
      await window.__TAURI__.core.invoke('kv_put', { key, dataBase64: bytesToBase64(data) });
      return;
    } catch (e) {
      console.warn('native save failed', e);
    }
  }
  try {
    const database = await openDb();
    await new Promise((resolve, reject) => {
      const transaction = database.transaction(STORE, 'readwrite');
      transaction.objectStore(STORE).put(data, key);
      transaction.oncomplete = () => resolve();
      transaction.onerror = () => reject(transaction.error);
      transaction.onabort = () => reject(transaction.error);
    });
    return;
  } catch (e) {
    console.warn('IndexedDB save failed', e);
  }
  try {
    localStorage.setItem('kv:' + key, bytesToBase64(data));
  } catch (e) {
    console.warn('could not save', key, e);
  }
}
