import { WeekNav } from './week.js';
import { TaskManager } from './task.js';
import { DragSort } from './drag.js';
import { SummaryPanel } from './summary.js';
import { ThemeManager } from './theme.js';
import { SettingsPanel } from './settings.js';
import { PlanPanel } from './plan.js';

window.invoke = function(cmd, args) {
  if (window.__TAURI__?.core?.invoke) {
    return window.__TAURI__.core.invoke(cmd, args);
  }
  if (window.__TAURI_INTERNALS__?.invoke) {
    return window.__TAURI_INTERNALS__.invoke(cmd, args);
  }
  return Promise.reject(new Error('Tauri IPC 不可用'));
};

window.showToast = function(message, isError = false) {
  const existing = document.querySelector('.toast');
  if (existing) existing.remove();

  const toast = document.createElement('div');
  toast.className = 'toast';
  toast.style.background = isError ? 'var(--danger)' : 'var(--text)';
  toast.textContent = message;
  document.body.appendChild(toast);
  setTimeout(() => toast.remove(), 3000);
};

class App {
  constructor() {
    this.taskManager = new TaskManager();
    this.summaryPanel = new SummaryPanel();
    this.themeManager = new ThemeManager();
    this.settingsPanel = new SettingsPanel();
    this.planPanel = new PlanPanel();

    this.weekNav = new WeekNav((date) => this.onDateChange(date));
    this.dragSort = new DragSort(this.taskManager);

    this.taskManager.onTaskChange = () => {
      this.summaryPanel.updateStats(this.weekNav.getWeekRange());
      this.loadTaskCounts();
    };

    this.planPanel.onConfirm = () => {
      this.taskManager.loadTasks(this.weekNav.getSelectedDate());
      this.summaryPanel.updateStats(this.weekNav.getWeekRange());
      this.loadTaskCounts();
    };

    this.onDateChange(this.weekNav.getSelectedDate());
  }

  async onDateChange(date) {
    await this.taskManager.loadTasks(date);
    await this.summaryPanel.updateStats(this.weekNav.getWeekRange());
    await this.loadTaskCounts();
  }

  async loadTaskCounts() {
    const weekRange = this.weekNav.getWeekRange();
    const counts = {};
    for (const date of weekRange.dates) {
      try {
        const tasks = await window.invoke('get_tasks', { date });
        counts[date] = tasks.length;
      } catch (e) {
        counts[date] = 0;
      }
    }
    this.weekNav.setTaskCounts(counts);
  }

  async refresh() {
    await this.onDateChange(this.weekNav.getSelectedDate());
  }
}

try {
  window.__app = new App();
  console.log('App 初始化成功');
} catch (e) {
  console.error('App 初始化失败:', e);
  document.body.innerHTML = '<div style="padding:40px;color:red;font-size:18px;">应用初始化失败: ' + e.message + '</div>';
}
