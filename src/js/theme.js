export class ThemeManager {
  constructor() {
    this.themeBtn = document.getElementById('themeBtn');
    this.themeBtn.addEventListener('click', () => this.toggle());
    this.currentTheme = 'light';
    this.load();
  }

  async load() {
    try {
      const settings = await window.invoke('get_settings');
      const theme = settings.theme || 'light';
      this.apply(theme);
    } catch (e) {
      this.apply('light');
    }
  }

  apply(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    this.themeBtn.textContent = theme === 'dark' ? '☀️' : '🌙';
    this.currentTheme = theme;
  }

  async toggle() {
    const newTheme = this.currentTheme === 'dark' ? 'light' : 'dark';
    this.apply(newTheme);
    try {
      await window.invoke('save_setting', { key: 'theme', value: newTheme });
    } catch (e) {
      console.error('保存主题失败:', e);
    }
  }
}
