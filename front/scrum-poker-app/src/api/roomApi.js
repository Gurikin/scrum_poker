import instance from './axiosConfig';

const BASE_URL = process.env.REACT_APP_BACK_HOST_NAME;

export const createRoom = async (userName) => {
    const response = await instance.post(`${BASE_URL}/room`, {
        userName
    });
    return response.data;
};