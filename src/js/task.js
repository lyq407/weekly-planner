export class TaskManager {
  constructor() {
    this.taskListEl = document.getElementById('taskList');
    this.emptyStateEl = document.getElementById('emptyState');
    this.taskInputEl = document.getElementById('taskInput');
    this.prioritySelectEl = document.getElementById('prioritySelect');
    this.addTaskBtnEl = document.getElementById('addTaskBtn');
    this.panelTitleEl = document.getElementById('taskPanelTitle');

    this.tasks = [];
    this.onTaskChange = null;

    this.addTaskBtnEl.addEventListener('click', () => this.handleAdd());
    this.taskInputEl.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') this.handleAdd();
    });
  }

  async loadTasks(date) {
    const dateObj = new Date(date + 'T00:00:00');
    const month = dateObj.getMonth() + 1;
    const day = dateObj.getDate();
    const dayNames = ['周日','周一','周二','周三','周四','周五','周六'];
    this.panelTitleEl.textContent = `${month}月${day}日 · ${dayNames[dateObj.getDay()]} 任务列表`;

    try {
      this.tasks = await window.invoke('get_tasks', { date });
      this.render();
    } catch (e) {
      console.error('加载任务失败:', e);
      this.tasks = [];
      this.render();
    }
  }

  async handleAdd() {
    const title = this.taskInputEl.value.trim();
    if (!title) {
      window.showToast('请输入任务标题', true);
      return;
    }

    const priority = this.prioritySelectEl.value;
    const date = window.__app?.weekNav?.getSelectedDate();
    if (!date) {
      window.showToast('未选择日期', true);
      return;
    }

    try {
      const task = await window.invoke('add_task', { date, title, priority });
      this.tasks.push(task);
      this.taskInputEl.value = '';
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('添加任务失败:', e);
      window.showToast('添加失败: ' + e, true);
    }
  }


  async toggleComplete(task) {
    try {
      const updated = await window.invoke('update_task', {
        id: task.id,
        completed: !task.completed,
      });
      const idx = this.tasks.findIndex(t => t.id === task.id);
      if (idx !== -1) this.tasks[idx] = updated;
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('更新任务失败:', e);
    }
  }

  async deleteTask(task) {
    if (!confirm('确定删除这个任务吗？')) return;
    try {
      await window.invoke('delete_task', { id: task.id });
      this.tasks = this.tasks.filter(t => t.id !== task.id);
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('删除任务失败:', e);
    }
  }

  async editTask(task, newTitle) {
    if (!newTitle.trim() || newTitle === task.title) return;
    try {
      const updated = await window.invoke('update_task', {
        id: task.id,
        title: newTitle.trim(),
      });
      const idx = this.tasks.findIndex(t => t.id === task.id);
      if (idx !== -1) this.tasks[idx] = updated;
      this.render();
    } catch (e) {
      console.error('编辑任务失败:', e);
    }
  }

  render() {
    if (this.tasks.length === 0) {
      this.taskListEl.innerHTML = '';
      this.emptyStateEl.style.display = '';
      return;
    }

    this.emptyStateEl.style.display = 'none';

    this.taskListEl.innerHTML = this.tasks.map(task => {
      const priorityLabel = { high: '高', medium: '中', low: '低' }[task.priority] || '中';
      const detail = task.detail || '';
      return `
        <div class="task-item ${task.completed ? 'completed' : ''}" data-id="${task.id}" draggable="true">
          <div class="task-check ${task.completed ? 'done' : ''}" data-id="${task.id}">
            ${task.completed ? '✓' : ''}
          </div>
          <div class="task-content">
            <div class="task-main-row">
              <span class="priority-tag priority-${task.priority}">${priorityLabel}</span>
              <span class="task-title">${this.escapeHtml(task.title)}</span>
            </div>
            ${detail ? `<div class="task-detail">${this.escapeHtml(detail)}</div>` : ''}
          </div>
          <span class="task-delete" data-id="${task.id}">✕</span>
        </div>
      `;
    }).join('');

    this.taskListEl.querySelectorAll('.task-check').forEach(el => {
      el.addEventListener('click', () => {
        const task = this.tasks.find(t => t.id === Number(el.dataset.id));
        if (task) this.toggleComplete(task);
      });
    });

    this.taskListEl.querySelectorAll('.task-delete').forEach(el => {
      el.addEventListener('click', () => {
        const task = this.tasks.find(t => t.id === Number(el.dataset.id));
        if (task) this.deleteTask(task);
      });
    });

    this.taskListEl.querySelectorAll('.task-title').forEach(el => {
      el.addEventListener('dblclick', () => {
        const task = this.tasks.find(t => t.id === Number(el.closest('.task-item').dataset.id));
        if (task) this.startEdit(el, task);
      });
    });
  }

  startEdit(el, task) {
    const input = document.createElement('input');
    input.type = 'text';
    input.value = task.title;
    input.className = 'task-title-input';
    el.replaceWith(input);
    input.focus();
    input.select();

    const save = () => { this.editTask(task, input.value); };
    input.addEventListener('blur', save);
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') input.blur();
      if (e.key === 'Escape') { input.value = task.title; input.blur(); }
    });
  }

  escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }

  getTasks() { return this.tasks; }
}
