export function createImage(bytes, mime, onLoad) {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const img = new Image();
  img.onload = () => onLoad();
  img.src = url;
  return img;
}


function importBytes(bytes, mime, maxSide, x, y, cb) {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const img = new Image();
  img.onload = () => {
    const w = img.naturalWidth;
    const h = img.naturalHeight;
    if (Math.max(w, h) <= maxSide && bytes.length <= 6e6) {
      URL.revokeObjectURL(url);
      cb(bytes, mime, w, h, x, y);
      return;
    }
    const scale = Math.min(1, maxSide / Math.max(w, h));
    const cw = Math.max(1, Math.round(w * scale));
    const ch = Math.max(1, Math.round(h * scale));
    const canvas = document.createElement('canvas');
    canvas.width = cw;
    canvas.height = ch;
    canvas.getContext('2d').drawImage(img, 0, 0, cw, ch);
    canvas.toBlob(
      (blob) => {
        URL.revokeObjectURL(url);
        if (!blob) {
          cb(bytes, mime, w, h, x, y);
          return;
        }
        blob.arrayBuffer().then((buf) => cb(new Uint8Array(buf), blob.type || 'image/png', cw, ch, x, y));
      },
      'image/webp',
      0.92
    );
  };
  img.onerror = () => URL.revokeObjectURL(url);
  img.src = url;
}

function importFiles(files, maxSide, x, y, cb) {
  let found = false;
  for (const file of files) {
    if (!file || !file.type || !file.type.startsWith('image/')) continue;
    found = true;
    file.arrayBuffer().then((buf) => importBytes(new Uint8Array(buf), file.type, maxSide, x, y, cb));
  }
  return found;
}

export function imagesFromPaste(event, maxSide, cb) {
  try {
    const items = event.clipboardData && event.clipboardData.items;
    if (!items) return false;
    const files = [];
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      if (item.kind === 'file' && item.type.startsWith('image/')) {
        const file = item.getAsFile();
        if (file) files.push(file);
      }
    }
    return importFiles(files, maxSide, NaN, NaN, cb);
  } catch (e) {
    console.warn('paste: could not read the clipboard', e);
    return false;
  }
}

export function imagesFromDrop(event, maxSide, cb) {
  try {
    const list = event.dataTransfer ? event.dataTransfer.files : null;
    const files = [];
    for (let i = 0; list && i < list.length; i++) files.push(list[i]);
    return importFiles(files, maxSide, event.clientX, event.clientY, cb);
  } catch (e) {
    console.warn('drop: could not read the files', e);
    return false;
  }
}

export function pickImages(maxSide, cb) {
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = 'image/*';
  input.multiple = true;
  input.onchange = () => importFiles(Array.from(input.files), maxSide, NaN, NaN, cb);
  input.click();
}

export function downloadBytes(name, bytes, mime) {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
