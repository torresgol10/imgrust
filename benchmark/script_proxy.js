import http from 'k6/http';
import { check, sleep } from 'k6';

export let options = {
    scenarios: {
        imgproxy: {
            executor: 'constant-vus',
            vus: 10,
            duration: '30s',
            exec: 'testImgproxy',
        },
    },
    thresholds: {
        http_req_duration: ['p(95)<500'], // 95% of requests should be below 500ms
    },
};

const TEST_IMG = 'https://placehold.co/1000x1000.jpg';

export function testImgproxy() {
    const url = `http://host.docker.internal:8080/insecure/rs:fill:300:300/plain/${TEST_IMG}`;
    const res = http.get(url);
    check(res, {
        'status is 200': (r) => r.status === 200,
    });
    sleep(1);
}
