import numpy as np
import matplotlib.pyplot as plt
from skimage.color import lab2rgb
from dinsmore.image import blur

plt.style.use("root")

SCALE = 1.7

def ortho(pos3):
    return np.array([
        np.array([np.sqrt(1/6), np.sqrt(1/6), -np.sqrt(2/3)]) @ pos3,
        np.array([-np.sqrt(1/2), np.sqrt(1/2), 0]) @ pos3
    ]) / SCALE

def main(image_size):
    np.random.seed(429091248)
    n_pixels = 8
    image = np.zeros((image_size, image_size, 4))
    R = int(image.shape[0]/2)
    colors = np.ones((3, n_pixels, n_pixels, 4))

    for i in range(3):
        for x in range(n_pixels):
            for y in range(n_pixels):
                pos3 = [0,0,0]
                pos3[i] = 1
                pos3[(i+1)%3] = (x / (n_pixels/2)) - 1
                pos3[(i+2)%3] = (y / (n_pixels/2)) - 1
                pos2 = ortho(pos3)
                theta = np.arctan2(pos2[1],pos2[0]) - 2*np.pi/3
                lab = np.array((60, 0.4*128 * np.sin(theta), 0.4*128 * np.cos(theta)))
                lab += (np.random.random(3) - 0.5) * 10
                colors[i,x,y,:3] = lab2rgb(lab, illuminant="D65", observer="2", channel_axis=-1)

    look = np.array([1,1,1])

    for x in range(image.shape[0]):
        px = (x - R) / R * SCALE
        for y in range(image.shape[1]):
            py = (y - R) / R * SCALE
            pos = np.array([-np.sqrt(1/2), np.sqrt(1/2), 0]) * py + np.array([np.sqrt(1/6), np.sqrt(1/6), -np.sqrt(2/3)]) * px
            alphas = [(1 - pos[i]) for i in range(3)]
            cube_index = np.argmin(alphas)
            pos = pos + alphas[cube_index] * look
            pos *= 0.999
            ix = int(np.floor((pos[(cube_index+1)%3]/2 + 0.5) * n_pixels))
            iy = int(np.floor((pos[(cube_index+2)%3]/2 + 0.5) * n_pixels))
            if 0 <= ix < n_pixels and 0 <= iy < n_pixels:
                image[x, y] = colors[cube_index, ix, iy]

    points = [
        [(1,1,1),(1,1,-1)],
        [(1,1,1),(-1,1,1)],
        [(1,1,1),(1,-1,1)],
        [(1,-1,1),(-1,-1,1)],
        [(1,-1,1),(1,-1,-1)],
        [(-1,1,1), (-1,-1,1)],
        [(-1,1,1), (-1,1,-1)],
        [(1,1,-1), (-1,1,-1)],
        [(1,1,-1), (1,-1,-1)],
    ]

    for start, end in points:
        radius = max(0.015, 1/R)
        ortho_start = ortho(start)
        ortho_delt = ortho(end) - ortho_start
        max_length2 = ortho_delt@ortho_delt
        for x in range(image.shape[0]):
            for y in range(image.shape[1]):
                pos = np.array([(x - R) / R, (y - R) / R]) - ortho_start
                alpha = np.clip(pos @ ortho_delt / max_length2, 0, 1)
                delta = ortho_delt * alpha - pos
                if np.sqrt(delta[0]**2 + delta[1]**2) > radius: continue
                image[x,y] = [1,1,1,1]

    plt.imsave(f"icon-{image_size}.png", image)

if __name__ == "__main__":
    main(1028)
    main(512)
    main(256)
    main(128)
    main(64)
    main(32)