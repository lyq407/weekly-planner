export class DragSort {
  constructor(taskManager) {
    this.taskManager = taskManager;
    this.dragEl = null;

    const listEl = document.getElementById('taskList');
    listEl.addEventListener('dragstart', (e) => this.onDragStart(e));
    listEl.addEventListener('dragover', (e) => this.onDragOver(e));
    listEl.addEventListener('dragend', (e) => this.onDragEnd(e));
    listEl.addEventListener('drop', (e) => this.onDrop(e));
  }

  onDragStart(e) {
    const item = e.target.closest('.task-item');
    if (!item) return;
    this.dragEl = item;
    item.classList.add('dragging');
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', item.dataset.id);
  }

  onDragOver(e) {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';

    const listEl = document.getElementById('taskList');
    const items = [...listEl.querySelectorAll('.task-item:not(.dragging)')];
    const afterEl = items.reduce((closest, child) => {
      const box = child.getBoundingClientRect();
      const offset = e.clientY - box.top - box.height / 2;
      if (offset < 0 && offset > closest.offset) {
        return { offset, element: child };
      }
      return closest;
    }, { offset: Number.NEGATIVE_INFINITY }).element;

    if (this.dragEl) {
      if (afterEl) {
        listEl.insertBefore(this.dragEl, afterEl);
      } else {
        listEl.appendChild(this.dragEl);
      }
    }
  }

  onDrop(e) { e.preventDefault(); }

  async onDragEnd() {
    if (!this.dragEl) return;
    this.dragEl.classList.remove('dragging');
    this.dragEl = null;

    const listEl = document.getElementById('taskList');
    const ids = [...listEl.querySelectorAll('.task-item')].map(el => Number(el.dataset.id));

    try {
      await window.invoke('reorder_tasks', { taskIds: ids });
      const tasks = this.taskManager.getTasks();
      const sorted = ids.map(id => tasks.find(t => t.id === id)).filter(Boolean);
      this.taskManager.tasks = sorted;
    } catch (err) {
      console.error('排序保存失败:', err);
    }
  }
}
