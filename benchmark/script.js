import http from 'k6/http';
import { check, sleep } from 'k6';

export let options = {
  scenarios: {
    image_service: {
      executor: 'constant-vus',
      vus: 10,
      duration: '30s',
      exec: 'testImageService',
    },
    imgproxy: {
      executor: 'constant-vus',
      vus: 10,
      duration: '30s',
      exec: 'testImgproxy',
      startTime: '35s', // Run after image-service to avoid interfering, or run parallel if preferred. Let's run sequential for clearer isolation.
    },
  },
  thresholds: {
    http_req_duration: ['p(95)<500'], // 95% of requests should be below 500ms
  },
};

const IMAGE_URL = 'https://upload.wikimedia.org/wikipedia/commons/thumb/d/d9/Edsger_Wybe_Dijkstra.jpg/600px-Edsger_Wybe_Dijkstra.jpg';
// Using a stable external image. 
// Note: In a real tough benchmark, we'd want to avoid external network dependencies by hosting the image locally, 
// but for a quick comparison, this should suffice if the internet connection is stable.
// Better: Use a simple placeholder service or hosted file if possible, or same network.
// Let's us a placeholder that is fast.
const TEST_IMG = 'https://placehold.co/1000x1000.jpg'; 

export function testImageService() {
  // host.docker.internal works for Docker Desktop on Windows to reach host localhost
  const url = `http://host.docker.internal:3000/process?url=${encodeURIComponent(TEST_IMG)}&w=300&h=300&q=80`;
  
  const res = http.get(url);
  check(res, {
    'status is 200': (r) => r.status === 200,
    'content type is image': (r) => r.headers['Content-Type'] && r.headers['Content-Type'].includes('image'),
  });
  sleep(1);
}

export function testImgproxy() {
  // imgproxy URL format (insecure): /insecure/rs:fill:width:height/plain/url
  // We match the transformations: resize to 300x300.
  const url = `http://host.docker.internal:8080/insecure/rs:fill:300:300/plain/${TEST_IMG}`;
  
  const res = http.get(url);
  check(res, {
    'status is 200': (r) => r.status === 200,
    'content type is image': (r) => r.headers['Content-Type'] && r.headers['Content-Type'].includes('image'),
  });
  sleep(1);
}
