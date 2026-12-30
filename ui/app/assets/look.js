// Vẽ đúng giao diện sáng tối và ngôn ngữ ngay từ khung hình đầu, trước khi dữ liệu mở xong.
// App ghi lại `blitz-look` mỗi khi người dùng đổi trong Cài đặt, xem `look` trong main.rs.
{
  const root = document.documentElement;
  const night = matchMedia('(prefers-color-scheme: dark)');
  const { theme = 'auto', lang = 'en' } = JSON.parse(localStorage.getItem('blitz-look') ?? '{}');
  root.dataset.theme = theme;
  root.lang = lang;
  // Chỉ có trên Android, xem AppActivity.kt: lấy mép máy, và báo để đổi màu chữ trên thanh trạng thái.
  if (window.BlitzBars) {
    root.style.cssText += window.BlitzBars.edges();
    const tell = () => window.BlitzBars.dark(root.dataset.theme === 'dark' || (root.dataset.theme !== 'light' && night.matches));
    new MutationObserver(tell).observe(root, { attributeFilter: ['data-theme'] });
    night.addEventListener('change', tell);
    tell();
  }
}
