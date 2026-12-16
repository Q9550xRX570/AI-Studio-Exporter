import '@fontsource-variable/google-sans-flex';
import '@fontsource-variable/google-sans-code';
import '@fontsource-variable/inter';
import 'material-symbols/outlined.css';

import './tokens/antigravity.tokens.css';
import './tokens/aistudio.tokens.css';
import './tokens/base.css';

import { mount } from 'svelte';
import App from './App.svelte';

const target = document.getElementById('app');
if (target) {
  mount(App, { target });
}
