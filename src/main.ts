import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

// Tarayıcı sağ tık menüsünü metin alanları dışında kapat (masaüstü uygulaması hissi)
document.addEventListener('contextmenu', (e) => {
  const t = e.target as HTMLElement;
  if (!t.closest('input, textarea, [contenteditable]')) e.preventDefault();
});

mount(App, { target: document.getElementById('app')! });
