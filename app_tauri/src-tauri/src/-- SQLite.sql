-- SQLite
INSERT INTO tb_videos (ruta, descripcion) 
VALUES ('http://localhost:8080/videos/video8.mp4', 'video demostrativo 8');

SELECT * FROM tb_videos

DELETE FROM tb_videos WHERE id = 8;