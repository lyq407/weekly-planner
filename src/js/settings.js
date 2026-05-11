export class SettingsPanel {
  constructor() {
    this.modal = document.getElementById('settingsModal');
    this.aiBaseUrlEl = document.getElementById('aiBaseUrl');
    this.aiModelEl = document.getElementById('aiModel');
    this.aiApiKeyEl = document.getElementById('aiApiKey');

    document.getElementById('settingsBtn').addEventListener('click', () => this.open());
    document.getElementById('closeSettings').addEventListener('click', () => this.close());
    document.getElementById('saveSettings').addEventListener('click', () => this.save());
    document.getElementById('testConnection').addEventListener('click', () => this.testConnection());
    document.getElementById('exportJson').addEventListener('click', () => this.exportJson());
    document.getElementById('importJson').addEventListener('click', () => this.importJson());
    document.getElementById('exportCsv').addEventListener('click', () => this.exportCsv());

    this.modal.addEventListener('click', (e) => {
      if (e.target === this.modal) this.close();
    });
  }

  async open() {
    this.modal.style.display = '';
    try {
      const settings = await window.invoke('get_settings');
      this.aiBaseUrlEl.value = settings.ai_base_url || '';
      this.aiModelEl.value = settings.ai_model || '';
      this.aiApiKeyEl.value = settings.ai_api_key || '';
    } catch (e) {
      console.error('加载设置失败:', e);
    }
  }

  close() { this.modal.style.display = 'none'; }

  async save() {
    try {
      await window.invoke('save_setting', {
        key: 'ai_base_url', value: this.aiBaseUrlEl.value
      });
      await window.invoke('save_setting', {
        key: 'ai_model', value: this.aiModelEl.value
      });
      await window.invoke('save_setting', {
        key: 'ai_api_key', value: this.aiApiKeyEl.value
      });
      window.showToast('设置已保存');
      this.close();
    } catch (e) {
      window.showToast('保存失败: ' + e, true);
    }
  }

  async testConnection() {
    const btn = document.getElementById('testConnection');
    btn.disabled = true;
    btn.textContent = '测试中...';
    try {
      const result = await window.invoke('test_ai_connection');
      window.showToast(result);
    } catch (e) {
      window.showToast('连接失败: ' + e, true);
    } finally {
      btn.disabled = false;
      btn.textContent = '测试连接';
    }
  }

  async exportJson() {
    try {
      const data = await window.invoke('export_json');
      this.downloadFile('weekly-planner-backup.json', data, 'application/json');
      window.showToast('JSON 导出成功');
    } catch (e) {
      window.showToast('导出失败: ' + e, true);
    }
  }

  importJson() {
    const input = document.getElementById('fileInput');
    input.onchange = async () => {
      const file = input.files[0];
      if (!file) return;
      if (!confirm('导入会覆盖现有数据，确定继续吗？')) return;

      const text = await file.text();
      try {
        await window.invoke('import_json', { data: text });
        window.showToast('导入成功');
        this.close();
        window.__app?.refresh();
      } catch (e) {
        window.showToast('导入失败: ' + e, true);
      }
      input.value = '';
    };
    input.click();
  }

  async exportCsv() {
    const weekRange = window.__app?.weekNav?.getWeekRange();
    if (!weekRange) return;
    try {
      const csv = await window.invoke('export_csv', {
        year: weekRange.year, week: weekRange.week,
      });
      this.downloadFile(`weekly-tasks-${weekRange.year}-W${weekRange.week}.csv`, csv, 'text/csv');
      window.showToast('CSV 导出成功');
    } catch (e) {
      window.showToast('导出失败: ' + e, true);
    }
  }

  downloadFile(filename, content, mimeType) {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  }
}
