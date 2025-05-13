import React, { useState, useEffect } from 'react';
import { useParams } from 'react-router-dom';
import { getRoom, submitEstimate } from '../api/roomApi';
import GradeSelect from '../components/room/GradeSelect';
import ParticipantsList from '../components/room/ParticipantsList';
import CopyRoomLinkButton from '../components/room/CopyRoomLinkButton';
import RoomAccessModal from '../components/room/RoomAccessModal';

const RoomPage = () => {
  const { roomId } = useParams();
  const [roomData, setRoomData] = useState(null);
  const [userName, setUserName] = useState(''); // Добавляем состояние для имени
  const [selectedGrade, setSelectedGrade] = useState(null);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState(null);
  const [showAccessModal, setShowAccessModal] = useState(false);
  const [isCheckingAccess, setIsCheckingAccess] = useState(true);

  useEffect(() => {
    const checkAccess = async () => {
      try {
        const data = await getRoom(roomId);
        setRoomData(data);

        // Проверяем, есть ли пользователь в комнате
        const storedName = localStorage.getItem('scrumPokerUserName');
        // if (isNameTaken) {
        //   setError('This name is already taken in this room');
        //   setShowAccessModal(true);
        //   setIsCheckingAccess(false);
        //   return;
        // }
        const isParticipant = data?.Ok?.participants.some(
          p => p.user_name === storedName
        );

        if (!isParticipant && !storedName) {
          setShowAccessModal(true);
        } else {
          setUserName(storedName);
        }
      } catch (err) {
        console.error('Error checking access:', err);
      } finally {
        setIsCheckingAccess(false);
      }
    };

    checkAccess();
  }, [roomId]);

  const handleJoinRoom = (name) => {
    localStorage.setItem('scrumPokerUserName', name);
    setUserName(name);
    setShowAccessModal(false);
    // Можно обновить данные комнаты
    getRoom(roomId).then(setRoomData);
  };

  useEffect(() => {
    const fetchRoomData = async () => {
      try {
        const data = await getRoom(roomId);
        setRoomData(data);

        // Получаем имя пользователя из localStorage или контекста
        const storedName = localStorage.getItem('scrumPokerUserName') || data?.Ok?.participants[0]?.user_name;
        setUserName(storedName);
      } catch (err) {
        setError('Failed to load room data');
      }
    };

    fetchRoomData();
  }, [roomId]);

  const handleSubmitEstimate = async () => {
    if (!selectedGrade || !userName) return;

    setIsSubmitting(true);
    try {
      await submitEstimate(roomId, userName, selectedGrade);
      // Обновляем данные комнаты после отправки
      const updatedData = await getRoom(roomId);
      setRoomData(updatedData);
    } catch (err) {
      setError('Failed to submit estimate');
    } finally {
      setIsSubmitting(false);
    }
  };

  if (isCheckingAccess) {
    return <div className="loading-spinner">Loading...</div>;
  }

  return (
    <div className="mat-app-background">
      {showAccessModal ? (
        <RoomAccessModal
          roomId={roomId}
          onJoin={handleJoinRoom}
        />
      ) : (
        <div className="room-container">
          <div className="room-header">
            <h2>Room: {roomId}</h2>
            <CopyRoomLinkButton roomId={roomId} />
          </div>

          {error && <div className="error-message">{error}</div>}

          <div className="user-info">
            <p>You are: <strong>{userName}</strong></p>
          </div>

          <GradeSelect
            grades={roomData?.Ok?.grade?.grade || []}
            selectedGrade={selectedGrade}
            onSelect={setSelectedGrade}
          />

          <button
            onClick={handleSubmitEstimate}
            disabled={!selectedGrade || isSubmitting}
          >
            {isSubmitting ? 'Submitting...' : 'Submit Estimate'}
          </button>

          <ParticipantsList
            participants={roomData?.Ok?.participants || []}
            estimates={roomData?.Ok?.estimates?.estimates || {}}
          />
        </div>
      )}
    </div>
  );
};

export default RoomPage;