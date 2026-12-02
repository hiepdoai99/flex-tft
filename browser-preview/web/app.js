(async function () {
  const loading = document.getElementById('loading');
  const fail = (error) => {
    loading.hidden = false;
    loading.style.display = 'flex';
    document.getElementById('status').textContent = 'Chưa khởi động được app.';
    const details = document.getElementById('error');
    details.hidden = false;
    details.textContent = String(error?.message ?? error) + '\nThử mở bằng Chrome hoặc Edge trên laptop. App cần WebGL để vẽ giao diện.';
    document.getElementById('reload').hidden = false;
  };
  document.getElementById('reload').addEventListener('click', () => location.reload());
  try {
    if (typeof WebAssembly !== 'object') throw new Error('Trình duyệt chưa hỗ trợ WebAssembly.');
    await wasm_bindgen({module_or_path: new URL('pkg/flex_tft_bg.wasm', location.href)});
    const app = new wasm_bindgen.WebHandle();
    window.flexTftApp = app;
    await app.start(document.getElementById('app'));
    loading.hidden = true;
    loading.style.display = 'none';
    window.flexTftReady = true;
    window.setInterval(() => {
      if (app.has_panicked()) fail(new Error('App đã dừng do lỗi. Tải lại để khôi phục bản đã lưu.'));
    }, 1500);
  } catch (error) {
    console.error(error);
    fail(error);
  }
})();
