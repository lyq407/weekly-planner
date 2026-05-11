export class SummaryPanel {
  constructor() {
    this.statTotalEl = document.getElementById('statTotal');
    this.statCompletedEl = document.getElementById('statCompleted');
    this.statPendingEl = document.getElementById('statPending');
    this.statRateEl = document.getElementById('statRate');
    this.scoreValueEl = document.getElementById('scoreValue');
    this.scoreFillEl = document.getElementById('scoreFill');
    this.aiSectionEl = document.getElementById('aiSection');
    this.aiAnalysisEl = document.getElementById('aiAnalysis');
    this.suggestionSectionEl = document.getElementById('suggestionSection');
    this.aiSuggestionsEl = document.getElementById('aiSuggestions');
    this.generateBtnEl = document.getElementById('generateBtn');

    this.generateBtnEl.addEventListener('click', () => this.handleGenerate());
  }

  async updateStats(weekRange) {
    let total = 0, completed = 0;
    for (const date of weekRange.dates) {
      try {
        const tasks = await window.invoke('get_tasks', { date });
        total += tasks.length;
        completed += tasks.filter(t => t.completed).length;
      } catch (e) {
        console.error('统计任务失败:', e);
      }
    }

    const pending = total - completed;
    const rate = total > 0 ? Math.round(completed / total * 100) : 0;

    this.statTotalEl.textContent = total;
    this.statCompletedEl.textContent = completed;
    this.statPendingEl.textContent = pending;
    this.statRateEl.textContent = rate + '%';

    try {
      const summary = await window.invoke('get_week_summary', {
        year: weekRange.year,
        week: weekRange.week,
      });
      if (summary) {
        this.renderAiSummary(summary);
      } else {
        this.clearAiSummary();
      }
    } catch (e) {
      this.clearAiSummary();
    }
  }

  renderAiSummary(summary) {
    this.scoreValueEl.textContent = summary.efficiency_score + ' / 100';
    this.scoreFillEl.style.width = summary.efficiency_score + '%';

    this.aiAnalysisEl.textContent = summary.ai_analysis;
    this.aiSectionEl.style.display = '';

    this.aiSuggestionsEl.innerHTML = summary.ai_suggestions
      .split('\n')
      .filter(s => s.trim())
      .map(s => s.replace(/^\d+\.\s*/, ''))
      .map(s => `• ${s}`)
      .join('<br>');
    this.suggestionSectionEl.style.display = '';
  }

  clearAiSummary() {
    this.scoreValueEl.textContent = '— / 100';
    this.scoreFillEl.style.width = '0%';
    this.aiSectionEl.style.display = 'none';
    this.suggestionSectionEl.style.display = 'none';
  }

  async handleGenerate() {
    const weekRange = window.__app?.weekNav?.getWeekRange();
    if (!weekRange) return;

    this.generateBtnEl.disabled = true;
    this.generateBtnEl.textContent = '⏳ 生成中...';

    try {
      const summary = await window.invoke('generate_ai_summary', {
        year: weekRange.year,
        week: weekRange.week,
      });
      this.renderAiSummary(summary);
      window.showToast('AI 总结生成成功');
    } catch (e) {
      window.showToast('生成失败: ' + e, true);
    } finally {
      this.generateBtnEl.disabled = false;
      this.generateBtnEl.textContent = '🤖 生成 AI 总结';
    }
  }
}
