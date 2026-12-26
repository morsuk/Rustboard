

export function isDesktop() {
  return !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
}

export function saveBase64(name, dataBase64) {
  window.__TAURI__.core.invoke('save_file', { name, dataBase64 }).catch((e) => console.error(e));
}

export function textToBase64(text) {
  const bytes = new TextEncoder().encode(text);
  let binary = '';
  bytes.forEach((b) => (binary += String.fromCharCode(b)));
  return btoa(binary);
}
