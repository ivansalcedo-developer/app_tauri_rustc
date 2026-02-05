

const { invoke } = window.__TAURI__.core;
const grid = document.getElementById('video-grid');

// 1. Variable para guardar el video que se está reproduciendo
let activeVideo = null;

async function loadVideos() {
  // Verificar Nginx
  await invoke('check_nginx_status');
  const videos = await invoke('get_videos');

  videos.forEach(videoData => {
    const card = document.createElement('div');
    card.className = 'video-card';

    // 2. Creamos el elemento video manualmente para tener mejor control
    const videoElement = document.createElement('video');
    videoElement.src = videoData.ruta;
    videoElement.loop = true;
    videoElement.controls = true;

    const description = document.createElement('p');
    description.textContent = videoData.descripcion;

    // 3. El "truco": Escuchar el evento 'play'
    videoElement.addEventListener('play', () => {
      // Si hay otro video reproduciéndose y no es este mismo...
      if (activeVideo && activeVideo !== videoElement) {
        activeVideo.pause(); // Pausamos el anterior
      }
      // Actualizamos quién es el video activo ahora
      activeVideo = videoElement;
    });

    card.appendChild(videoElement);
    card.appendChild(description);
    grid.appendChild(card);
  });
}

loadVideos();