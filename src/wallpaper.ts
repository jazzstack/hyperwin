import { convertFileSrc } from '@tauri-apps/api/core';
import { api, onSetMedia } from './api';
import type { MediaRequest } from './types';

const STAGE = 'stage';
const DURATION = 650;

function objectFitFor(fit: string): string {
  switch (fit) {
    case 'fill':
      return 'cover';
    case 'fit':
      return 'contain';
    case 'stretch':
      return 'fill';
    case 'center':
      return 'none';
    case 'span':
      return 'cover';
    default:
      return 'cover';
  }
}

function isVideo(path: string): boolean {
  const ext = path.split('.').pop()?.toLowerCase() ?? '';
  return ext === 'mp4' || ext === 'webm' || ext === 'mov';
}

function buildElement(req: MediaRequest): HTMLElement {
  const src = convertFileSrc(req.path);
  const el: HTMLElement = isVideo(req.path) ? document.createElement('video') : document.createElement('img');
  const style = el.style;
  style.position = 'absolute';
  style.inset = '0';
  style.width = '100%';
  style.height = '100%';
  style.objectFit = objectFitFor(req.fit);
  if (el instanceof HTMLVideoElement) {
    el.src = src;
    el.muted = true;
    el.loop = true;
    el.autoplay = true;
    el.playsInline = true;
    el.setAttribute('disablepictureinpicture', '');
    void el.play().catch(() => undefined);
  } else if (el instanceof HTMLImageElement) {
    el.src = src;
  }
  el.draggable = false;
  el.setAttribute('data-path', req.path);
  el.setAttribute('data-transition', req.transition);
  return el;
}

function setInitialState(el: HTMLElement, transition: string) {
  const style = el.style;
  style.transition = `all ${DURATION}ms cubic-bezier(0.4, 0, 0.2, 1)`;
  switch (transition) {
    case 'instant':
      break;
    case 'slide':
      style.transform = 'translateX(100%)';
      break;
    case 'zoom':
      style.opacity = '0';
      style.transform = 'scale(1.15)';
      break;
    case 'wipe':
      style.clipPath = 'inset(0 100% 0 0)';
      break;
    case 'crossfade':
      style.opacity = '0';
      break;
    case 'fade':
    default:
      style.opacity = '0';
      break;
  }
}

function animateIn(el: HTMLElement, transition: string) {
  const style = el.style;
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      style.opacity = '1';
      style.transform = 'none';
      style.clipPath = 'inset(0 0 0 0)';
    });
  });
  if (transition === 'instant') {
    style.opacity = '1';
  }
}

function showMedia(req: MediaRequest) {
  const stage = document.getElementById(STAGE);
  if (!stage) return;

  const current = stage.querySelector('img, video') as HTMLElement | null;
  if (current && current.getAttribute('data-path') === req.path) {
    return;
  }

  const transition = req.transition || 'fade';
  const el = buildElement(req);
  setInitialState(el, transition);
  stage.appendChild(el);

  if (transition === 'instant' || !current) {
    if (current) current.remove();
    requestAnimationFrame(() => {
      el.style.opacity = '1';
    });
    return;
  }

  if (current) current.style.zIndex = '1';
  el.style.zIndex = '2';
  animateIn(el, transition);

  window.setTimeout(() => {
    if (current && current.isConnected) current.remove();
  }, DURATION + 80);
}

function start() {
  document.documentElement.style.background = '#000';
  document.body.style.background = '#000';
  document.body.style.margin = '0';
  document.body.style.overflow = 'hidden';

  const stage = document.createElement('div');
  stage.id = STAGE;
  stage.style.position = 'fixed';
  stage.style.inset = '0';
  stage.style.overflow = 'hidden';
  stage.style.background = '#000';
  document.body.appendChild(stage);

  void api
    .rendererMedia()
    .then((m) => {
      if (m) showMedia(m);
    })
    .catch(() => undefined);

  void onSetMedia((req) => showMedia(req));
}

window.addEventListener('DOMContentLoaded', start);
