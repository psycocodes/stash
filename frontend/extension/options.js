'use strict';

const optionsForm = document.querySelector('#options-form');
const settingsMessage = document.querySelector('#settings-status');
const formatField = optionsForm.elements.format;
const qualityField = optionsForm.elements.quality;
const folderField = optionsForm.elements.folder;
const captionField = optionsForm.elements.captions;
const savedSettings = Demo.settings();

formatField.value = savedSettings.format;
Demo.setQualityOptions(qualityField, formatField.value, savedSettings.quality);
folderField.value = savedSettings.folder;
captionField.checked = savedSettings.captions;

optionsForm.addEventListener('input', () => {
  folderField.setCustomValidity('');
  settingsMessage.textContent = '';
});

formatField.addEventListener('change', () => {
  Demo.setQualityOptions(qualityField, formatField.value, qualityField.value);
});

optionsForm.addEventListener('submit', event => {
  event.preventDefault();
  const folder = folderField.value.trim();
  if (!folder) {
    folderField.setCustomValidity('Enter a folder name or path.');
    folderField.reportValidity();
    return;
  }

  const saved = Demo.write(Demo.settingsKey, {
    folder,
    captions: captionField.checked,
    format: formatField.value,
    quality: qualityField.value,
  });
  if (saved) folderField.value = folder;
  settingsMessage.dataset.tone = saved ? 'success' : 'error';
  settingsMessage.textContent = saved ? 'Settings saved.' : 'This browser could not save your settings.';
});

if (location.hash === '#destination') folderField.focus();
