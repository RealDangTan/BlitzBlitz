import init from './app.js';

// Giao diện gặp lỗi nặng thì mở lại trang: mọi dữ liệu đã nằm ở phần nền nên không mất gì.
// Vừa mở lại mà hỏng tiếp thì dừng và để người dùng bấm, không lặp mãi.
const KEY = 'blitz-fell';
addEventListener(KEY, () => {
  if (location.search.includes('sample')) return;
  const last = Number(sessionStorage.getItem(KEY) ?? 0);
  sessionStorage.setItem(KEY, String(Date.now()));
  if (Date.now() - last > 20000) return location.reload();
  if (document.documentElement.hasAttribute('data-desk')) return document.body.replaceChildren();
  const box = document.createElement('div');
  box.className = 'fell';
  const text = document.createElement('p');
  const en = document.documentElement.lang === 'en';
  text.textContent = en ? 'Something went wrong on this screen. Your data is safe.' : 'Giao diện vừa gặp lỗi. Dữ liệu của bạn vẫn còn nguyên.';
  const button = document.createElement('button');
  button.type = 'button';
  button.textContent = en ? 'Reopen' : 'Mở lại';
  button.addEventListener('click', () => location.reload());
  box.append(text, button);
  document.body.replaceChildren(box);
});

init().catch((why) => {
  console.error(why);
  // `main` chạy hỏng thì móc báo lỗi bên Rust đã lo; ở đây là khi chính file giao diện không nạp được.
  if (!(why instanceof WebAssembly.RuntimeError)) dispatchEvent(new Event(KEY));
});
