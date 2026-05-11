export class PlanPanel {
  constructor() {
    this.goalInput = document.getElementById('planGoalInput');
    this.generateBtn = document.getElementById('planGenerateBtn');
    this.previewEl = document.getElementById('planPreview');
    this.noteEl = document.getElementById('planNote');
    this.actionsEl = document.getElementById('planActions');
    this.confirmBtn = document.getElementById('planConfirmBtn');
    this.cancelBtn = document.getElementById('planCancelBtn');
    this.historyBtn = document.getElementById('planHistoryBtn');
    this.historyPanel = document.getElementById('planHistoryPanel');
    this.historyList = document.getElementById('planHistoryList');
    this.historyCloseBtn = document.getElementById('planHistoryCloseBtn');

    this.plannedTasks = [];
    this.onConfirm = null;

    this.generateBtn.addEventListener('click', () => this.handleGenerate());
    this.confirmBtn.addEventListener('click', () => this.handleConfirm());
    this.cancelBtn.addEventListener('click', () => this.handleCancel());
    this.historyBtn.addEventListener('click', () => this.toggleHistory());
    this.historyCloseBtn.addEventListener('click', () => this.hideHistory());

    this.goalInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && e.ctrlKey) this.handleGenerate();
    });
  }

  async handleGenerate() {
    const goal = this.goalInput.value.trim();
    if (!goal) {
      window.showToast('请输入目标', true);
      return;
    }

    const weekRange = window.__app?.weekNav?.getWeekRange();
    if (!weekRange) return;

    this.generateBtn.disabled = true;
    this.generateBtn.textContent = '生成中...';

    try {
      const [tasks, note] = await window.invoke('generate_plan', {
        goal,
        year: weekRange.year,
        week: weekRange.week,
      });

      this.plannedTasks = tasks;
      this.renderPreview(tasks);
      this.noteEl.textContent = note || '';
      this.noteEl.style.display = note ? '' : 'none';
      this.actionsEl.style.display = '';
    } catch (e) {
      window.showToast('生成失败: ' + e, true);
    } finally {
      this.generateBtn.disabled = false;
      this.generateBtn.textContent = '生成计划';
    }
  }

  renderPreview(tasks) {
    if (tasks.length === 0) {
      this.previewEl.innerHTML = '<p style="color:var(--text-secondary);">未生成任何任务</p>';
      return;
    }

    const grouped = {};
    for (const t of tasks) {
      if (!grouped[t.date]) grouped[t.date] = [];
      grouped[t.date].push(t);
    }

    const dayNames = ['周日', '周一', '周二', '周三', '周四', '周五', '周六'];
    const priorityLabel = { high: '高', medium: '中', low: '低' };

    let html = '';
    for (const date of Object.keys(grouped).sort()) {
      const d = new Date(date + 'T00:00:00');
      const dayName = dayNames[d.getDay()];
      const month = d.getMonth() + 1;
      const day = d.getDate();

      html += `<div class="plan-day">
        <div class="plan-day-header">${month}/${day} ${dayName}</div>`;

      for (const t of grouped[date]) {
        const pLabel = priorityLabel[t.priority] || '中';
        html += `<div class="plan-task">
          <span class="priority-tag priority-${t.priority}">${pLabel}</span>
          <div class="plan-task-content">
            <span class="plan-task-title">${this.escapeHtml(t.title)}</span>
            ${t.detail ? `<span class="plan-task-detail">${this.escapeHtml(t.detail)}</span>` : ''}
          </div>
        </div>`;
      }

      html += '</div>';
    }

    this.previewEl.innerHTML = html;
  }

  async handleConfirm() {
    if (this.plannedTasks.length === 0) return;

    let count = 0;
    for (const t of this.plannedTasks) {
      try {
        await window.invoke('add_task', {
          date: t.date,
          title: t.title,
          priority: t.priority,
          detail: t.detail || '',
        });
        count++;
      } catch (e) {
        console.error('添加任务失败:', e);
      }
    }

    window.showToast(`已添加 ${count} 个任务`);
    this.handleCancel();

    if (this.onConfirm) this.onConfirm();
  }

  handleCancel() {
    this.plannedTasks = [];
    this.previewEl.innerHTML = '';
    this.noteEl.textContent = '';
    this.noteEl.style.display = 'none';
    this.actionsEl.style.display = 'none';
  }

  toggleHistory() {
    if (this.historyPanel.style.display === 'none') {
      this.loadHistory();
      this.historyPanel.style.display = '';
    } else {
      this.hideHistory();
    }
  }

  hideHistory() {
    this.historyPanel.style.display = 'none';
  }

  async loadHistory() {
    try {
      const records = await window.invoke('get_plan_history');
      this.renderHistoryList(records);
    } catch (e) {
      console.error('加载历史记录失败:', e);
      this.historyList.innerHTML = '<div class="plan-history-empty">加载失败</div>';
    }
  }

  renderHistoryList(records) {
    if (!records || records.length === 0) {
      this.historyList.innerHTML = '<div class="plan-history-empty">暂无历史记录</div>';
      return;
    }

    this.historyList.innerHTML = records.map(r => {
      const date = r.created_at.replace('T', ' ').slice(0, 16);
      const weekLabel = `${r.year}年第${r.week}周`;
      return `<div class="plan-history-item" data-id="${r.id}">
        <span class="plan-history-goal" title="${this.escapeHtml(r.goal)}">${this.escapeHtml(r.goal)}</span>
        <span class="plan-history-meta">${weekLabel} · ${date}</span>
        <span class="plan-history-delete" data-id="${r.id}" title="删除">✕</span>
      </div>`;
    }).join('');

    this.historyList.querySelectorAll('.plan-history-item').forEach(item => {
      item.addEventListener('click', (e) => {
        if (e.target.classList.contains('plan-history-delete')) return;
        const id = Number(item.dataset.id);
        this.selectHistory(records.find(r => r.id === id));
      });
    });

    this.historyList.querySelectorAll('.plan-history-delete').forEach(btn => {
      btn.addEventListener('click', async (e) => {
        e.stopPropagation();
        const id = Number(btn.dataset.id);
        await this.deleteHistory(id);
      });
    });
  }

  selectHistory(record) {
    if (!record) return;

    this.goalInput.value = record.goal;

    let tasks;
    try {
      tasks = JSON.parse(record.tasks_json);
    } catch {
      tasks = [];
    }

    this.plannedTasks = tasks;
    this.renderPreview(tasks);
    this.noteEl.textContent = record.note || '';
    this.noteEl.style.display = record.note ? '' : 'none';
    this.actionsEl.style.display = '';
    this.hideHistory();
  }

  async deleteHistory(id) {
    try {
      await window.invoke('delete_plan_history', { id });
      this.loadHistory();
    } catch (e) {
      window.showToast('删除失败: ' + e, true);
    }
  }

  escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }
}
