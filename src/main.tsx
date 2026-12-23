import { render } from 'preact';
import './styles/theme.css';

async function bootstrap() {
  // DEV-only browser preview backend (stripped from production builds)
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
    await import('./dev/mockTauri');
  }
  const { App } = await import('./App');
  render(<App />, document.getElementById('app')!);
}

bootstrap();
