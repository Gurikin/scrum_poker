import React, { useEffect, useState } from 'react';
import { useParams } from 'react-router-dom';
import axios from 'axios';
import ParticipantsList from '../components/room/ParticipantsList';
import GradeSelect from '../components/room/GradeSelect';
import Spinner from '../components/common/Spinner';

const RoomPage = () => {
  const { roomId } = useParams();
  const [roomData, setRoomData] = useState(null);
  const [isLoading, setIsLoading] = useState(true);
  const [selectedGrade, setSelectedGrade] = useState(null);

  useEffect(() => {
    const fetchRoomData = async () => {
      try {
        const response = await axios.get(`${process.env.REACT_APP_BACK_HOST_NAME}/room/${roomId}`);
        console.log('room_data: ', JSON.stringify(response));
        setRoomData(response.data);
      } catch (error) {
        console.error('Error fetching room data:', error);
      } finally {
        setIsLoading(false);
      }
    };

    fetchRoomData();
  }, [roomId]);

  if (isLoading) {
    return (
      <div className="app-loading">
        <Spinner />
      </div>
    );
  }

  return (
    <div className="mat-app-background">
      <div className="room-container">
        <h2>Room: {roomId}</h2>

        <GradeSelect
          grades={roomData.Ok.grade.grade}
          selectedGrade={selectedGrade}
          onSelect={setSelectedGrade}
        />

        <ParticipantsList participants={roomData.Ok.participants} />
      </div>
    </div>
  );
};

export default RoomPage;