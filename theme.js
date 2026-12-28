// 1. When the page loads, apply the theme saved last time
const saved = localStorage.getItem('theme');
if (saved) {
  document.documentElement.dataset.theme = saved;
}

// 2. When the page is ready, make the button switch the theme
document.addEventListener('DOMContentLoaded', () => {
  const button = document.getElementById('theme-toggle');

  button.addEventListener('click', () => {
    const html = document.documentElement;

    if (html.dataset.theme === 'peach') {
      delete html.dataset.theme;
      localStorage.removeItem('theme');
    } else {
      html.dataset.theme = 'peach';
      localStorage.setItem('theme', 'peach');
    }
  });
});