export class WeekNav {
  constructor(onDateChange) {
    this.onDateChange = onDateChange;
    this.currentDate = new Date();
    this.selectedDate = new Date();
    this.taskCounts = {};

    this.navEl = document.getElementById('weekNav');
    this.weekInfoEl = document.getElementById('weekInfo');

    document.getElementById('prevWeek').addEventListener('click', () => this.changeWeek(-1));
    document.getElementById('nextWeek').addEventListener('click', () => this.changeWeek(1));
    document.getElementById('thisWeek').addEventListener('click', () => this.goToThisWeek());

    this.render();
  }

  getWeekDates(date) {
    const d = new Date(date);
    const day = d.getDay();
    const diff = d.getDate() - day + (day === 0 ? -6 : 1);
    const monday = new Date(d.setDate(diff));
    const dates = [];
    for (let i = 0; i < 7; i++) {
      const dd = new Date(monday);
      dd.setDate(monday.getDate() + i);
      dates.push(dd);
    }
    return dates;
  }

  getWeekNumber(date) {
    const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
    d.setUTCDate(d.getUTCDate() + 4 - (d.getUTCDay() || 7));
    const yearStart = new Date(Date.UTC(d.getUTCFullYear(), 0, 1));
    return Math.ceil(((d - yearStart) / 86400000 + 1) / 7);
  }

  formatDate(date) {
    const y = date.getFullYear();
    const m = String(date.getMonth() + 1).padStart(2, '0');
    const d = String(date.getDate()).padStart(2, '0');
    return `${y}-${m}-${d}`;
  }

  isToday(date) {
    const today = new Date();
    return date.getFullYear() === today.getFullYear() &&
           date.getMonth() === today.getMonth() &&
           date.getDate() === today.getDate();
  }

  changeWeek(delta) {
    this.currentDate.setDate(this.currentDate.getDate() + delta * 7);
    this.selectedDate = new Date(this.currentDate);
    this.render();
    this.onDateChange(this.formatDate(this.selectedDate));
  }

  goToThisWeek() {
    this.currentDate = new Date();
    this.selectedDate = new Date();
    this.render();
    this.onDateChange(this.formatDate(this.selectedDate));
  }

  setTaskCounts(counts) {
    this.taskCounts = counts;
    this.render();
  }

  render() {
    const dates = this.getWeekDates(this.currentDate);
    const weekNum = this.getWeekNumber(this.currentDate);
    const year = dates[0].getFullYear();

    this.weekInfoEl.textContent = `${year}年 · 第${weekNum}周`;

    const dayNames = ['周一', '周二', '周三', '周四', '周五', '周六', '周日'];
    const monthNames = ['1月','2月','3月','4月','5月','6月','7月','8月','9月','10月','11月','12月'];

    this.navEl.innerHTML = dates.map((date, i) => {
      const dateStr = this.formatDate(date);
      const isToday = this.isToday(date);
      const isSelected = this.formatDate(this.selectedDate) === dateStr;
      const count = this.taskCounts[dateStr] || 0;

      const classes = ['day-card'];
      if (isSelected) classes.push('active');
      if (isToday) classes.push('today');
      if (count > 0) classes.push('has-tasks');

      return `
        <div class="${classes.join(' ')}" data-date="${dateStr}">
          <div class="day-name">${dayNames[i]}${isToday ? ' · 今天' : ''}</div>
          <div class="day-date">${String(date.getDate()).padStart(2, '0')}</div>
          <div class="day-month">${monthNames[date.getMonth()]}</div>
          <div class="day-tasks">${count > 0 ? count + '项任务' : ''}</div>
        </div>
      `;
    }).join('');

    this.navEl.querySelectorAll('.day-card').forEach(card => {
      card.addEventListener('click', () => {
        this.selectedDate = new Date(card.dataset.date);
        this.render();
        this.onDateChange(card.dataset.date);
      });
    });
  }

  getSelectedDate() {
    return this.formatDate(this.selectedDate);
  }

  getWeekRange() {
    const dates = this.getWeekDates(this.currentDate);
    return {
      year: dates[0].getFullYear(),
      week: this.getWeekNumber(this.currentDate),
      dates: dates.map(d => this.formatDate(d))
    };
  }
}
